use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::error::{StepError, ValidationIssue, WorkflowError};
use crate::handler::StepHandler;
use crate::model::{BackoffStrategy, OnError, WorkflowDef};
use crate::template::TemplateEngine;

#[derive(Debug, Clone)]
pub struct WorkflowResult {
    pub outputs: serde_json::Value,
    pub steps_executed: usize,
    pub steps_skipped: usize,
}

pub struct WorkflowEngine<S: Send + Sync> {
    handlers: HashMap<String, Arc<dyn StepHandler<S>>>,
    workflows: HashMap<String, WorkflowDef>,
}

impl<S: Send + Sync + 'static> WorkflowEngine<S> {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            workflows: HashMap::new(),
        }
    }

    pub fn register(&mut self, handler: impl StepHandler<S> + 'static) {
        let name = handler.action_name().to_string();
        self.handlers.insert(name, Arc::new(handler));
    }

    pub fn load_workflow(&mut self, yaml: &str) -> Result<String, WorkflowError> {
        let def: WorkflowDef = serde_yaml::from_str(yaml)?;
        let name = def.name.clone();
        self.workflows.insert(name.clone(), def);
        Ok(name)
    }

    pub fn load_from_dir(&mut self, dir: &Path) -> Result<Vec<String>, WorkflowError> {
        let mut loaded = Vec::new();
        if !dir.exists() {
            return Ok(loaded);
        }
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("yaml")
                || path.extension().and_then(|e| e.to_str()) == Some("yml")
            {
                let content = std::fs::read_to_string(&path)?;
                let name = self.load_workflow(&content)?;
                loaded.push(name);
            }
        }
        Ok(loaded)
    }

    pub fn validate(&self) -> Vec<ValidationIssue> {
        let mut issues = Vec::new();
        for wf in self.workflows.values() {
            if wf.steps.is_empty() {
                issues.push(ValidationIssue {
                    workflow: wf.name.clone(),
                    step_id: None,
                    message: "workflow has no steps".to_string(),
                });
            }

            let declared_skills: std::collections::HashSet<&str> =
                wf.skills.iter().map(|s| s.name.as_str()).collect();

            let mut seen_ids = std::collections::HashSet::new();
            for step in &wf.steps {
                if !seen_ids.insert(&step.id) {
                    issues.push(ValidationIssue {
                        workflow: wf.name.clone(),
                        step_id: Some(step.id.clone()),
                        message: format!("duplicate step id: {}", step.id),
                    });
                }

                if !self.handlers.contains_key(&step.action) {
                    issues.push(ValidationIssue {
                        workflow: wf.name.clone(),
                        step_id: Some(step.id.clone()),
                        message: format!("unknown action: {}", step.action),
                    });
                }

                for skill_ref in &step.skills {
                    if !declared_skills.contains(skill_ref.as_str()) {
                        issues.push(ValidationIssue {
                            workflow: wf.name.clone(),
                            step_id: Some(step.id.clone()),
                            message: format!(
                                "references undeclared skill: {skill_ref}"
                            ),
                        });
                    }
                }
            }
        }
        issues
    }

    pub fn workflow_names(&self) -> Vec<&str> {
        self.workflows.keys().map(|s| s.as_str()).collect()
    }

    pub fn get_workflow(&self, name: &str) -> Option<&WorkflowDef> {
        self.workflows.get(name)
    }

    pub fn get_skills(&self, workflow_name: &str) -> Vec<&crate::model::SkillDef> {
        self.workflows
            .get(workflow_name)
            .map(|wf| wf.skills.iter().collect())
            .unwrap_or_default()
    }

    pub async fn run(
        &self,
        workflow_name: &str,
        inputs: serde_json::Value,
        state: &S,
    ) -> Result<WorkflowResult, WorkflowError> {
        let wf = self
            .workflows
            .get(workflow_name)
            .ok_or_else(|| WorkflowError::NotFound(workflow_name.to_string()))?;

        self.validate_inputs(wf, &inputs)?;

        let skills_map: HashMap<String, &crate::model::SkillDef> =
            wf.skills.iter().map(|s| (s.name.clone(), s)).collect();

        let mut tmpl = TemplateEngine::new(inputs);
        tmpl.set_skills(&wf.skills);
        let mut steps_executed = 0;
        let mut steps_skipped = 0;

        for step in &wf.steps {
            if let Some(cond) = &step.when {
                match tmpl.eval_condition(cond, &step.id) {
                    Ok(true) => {}
                    Ok(false) => {
                        tracing::debug!(step = %step.id, "condition false, skipping");
                        steps_skipped += 1;
                        continue;
                    }
                    Err(e) => return Err(e),
                }
            }

            let mut resolved_inputs = tmpl.resolve_inputs(&step.inputs, &step.id)?;

            if !step.skills.is_empty() {
                let step_skills: Vec<serde_json::Value> = step
                    .skills
                    .iter()
                    .filter_map(|name| {
                        skills_map.get(name).map(|s| {
                            serde_json::json!({
                                "name": s.name,
                                "description": s.description,
                            })
                        })
                    })
                    .collect();
                if let Some(obj) = resolved_inputs.as_object_mut() {
                    obj.insert(
                        "__skills__".to_string(),
                        serde_json::Value::Array(step_skills),
                    );
                }
            }

            let handler = self
                .handlers
                .get(&step.action)
                .ok_or_else(|| WorkflowError::ValidationError(
                    format!("unknown action: {}", step.action),
                ))?;

            let result = self
                .execute_with_retry(handler.as_ref(), &resolved_inputs, state, step)
                .await;

            match (result, &step.on_error) {
                (Ok(output), _) => {
                    tmpl.store_output(&step.id, output);
                    steps_executed += 1;
                }
                (Err(_), OnError::Ignore) => {
                    tracing::warn!(step = %step.id, "step failed but on_error=ignore");
                    tmpl.store_output(&step.id, serde_json::Value::Null);
                    steps_executed += 1;
                }
                (Err(e), OnError::Fail) => {
                    return Err(WorkflowError::StepFailed {
                        step_id: step.id.clone(),
                        source: e,
                    });
                }
            }
        }

        let outputs = if wf.outputs.is_empty() {
            serde_json::Value::Object(serde_json::Map::new())
        } else {
            tmpl.resolve_outputs(&wf.outputs, "__outputs__")?
        };

        Ok(WorkflowResult {
            outputs,
            steps_executed,
            steps_skipped,
        })
    }

    async fn execute_with_retry(
        &self,
        handler: &dyn StepHandler<S>,
        inputs: &serde_json::Value,
        state: &S,
        step: &crate::model::StepDef,
    ) -> Result<serde_json::Value, StepError> {
        let max_attempts = step.retry.as_ref().map_or(1, |r| r.max.max(1));
        let base_delay = step.retry.as_ref().map_or(1000, |r| r.delay_ms);
        let backoff = step
            .retry
            .as_ref()
            .map_or(&BackoffStrategy::Fixed, |r| &r.backoff);
        let timeout = step.timeout_ms;

        let mut last_err = None;

        for attempt in 0..max_attempts {
            if attempt > 0 {
                let delay = match backoff {
                    BackoffStrategy::Fixed => base_delay,
                    BackoffStrategy::Exponential => base_delay * 2u64.pow(attempt - 1),
                };
                tracing::debug!(
                    step = %step.id, attempt, delay_ms = delay, "retrying"
                );
                tokio::time::sleep(std::time::Duration::from_millis(delay)).await;
            }

            let fut = handler.execute(inputs.clone(), state);

            let result = if let Some(ms) = timeout {
                match tokio::time::timeout(std::time::Duration::from_millis(ms), fut).await {
                    Ok(r) => r,
                    Err(_) => Err(StepError::Internal(format!(
                        "timed out after {ms}ms"
                    ))),
                }
            } else {
                fut.await
            };

            match result {
                Ok(output) => return Ok(output),
                Err(e) => {
                    tracing::warn!(
                        step = %step.id, attempt, error = %e, "step attempt failed"
                    );
                    last_err = Some(e);
                }
            }
        }

        Err(last_err.unwrap())
    }

    fn validate_inputs(
        &self,
        wf: &WorkflowDef,
        inputs: &serde_json::Value,
    ) -> Result<(), WorkflowError> {
        let input_obj = inputs.as_object();

        for (name, def) in &wf.inputs {
            if def.required {
                let has_value = input_obj
                    .and_then(|obj| obj.get(name))
                    .map_or(false, |v| !v.is_null());

                if !has_value && def.default.is_none() {
                    return Err(WorkflowError::InputError(format!(
                        "missing required input: {name}"
                    )));
                }
            }

            if !def.allowed_values.is_empty() {
                if let Some(val) = input_obj.and_then(|obj| obj.get(name)) {
                    if !def.allowed_values.contains(val) {
                        return Err(WorkflowError::InputError(format!(
                            "input `{name}` value {val} not in allowed values: {:?}",
                            def.allowed_values
                        )));
                    }
                }
            }
        }

        Ok(())
    }
}

impl<S: Send + Sync + 'static> Default for WorkflowEngine<S> {
    fn default() -> Self {
        Self::new()
    }
}
