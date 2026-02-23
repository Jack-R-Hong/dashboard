use async_trait::async_trait;
use workflow_engine::{StepError, StepHandler, WorkflowEngine};

struct AgentHandler;

#[async_trait]
impl StepHandler<TestState> for AgentHandler {
    fn action_name(&self) -> &str {
        "agent.execute"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        _state: &TestState,
    ) -> Result<serde_json::Value, StepError> {
        let skills = inputs.get("__skills__").cloned().unwrap_or(serde_json::json!([]));
        let prompt = inputs["prompt"].as_str().unwrap_or_default().to_string();
        Ok(serde_json::json!({
            "response": format!("executed with prompt: {prompt}"),
            "skills_used": skills,
        }))
    }
}

struct TestState {
    multiplier: i64,
}

struct AddHandler;

#[async_trait]
impl StepHandler<TestState> for AddHandler {
    fn action_name(&self) -> &str {
        "math.add"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        _state: &TestState,
    ) -> Result<serde_json::Value, StepError> {
        let a = inputs["a"].as_i64().unwrap_or(0);
        let b = inputs["b"].as_i64().unwrap_or(0);
        Ok(serde_json::json!({ "result": a + b }))
    }
}

struct MultiplyHandler;

#[async_trait]
impl StepHandler<TestState> for MultiplyHandler {
    fn action_name(&self) -> &str {
        "math.multiply"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        state: &TestState,
    ) -> Result<serde_json::Value, StepError> {
        let value = inputs["value"].as_i64().unwrap_or(0);
        Ok(serde_json::json!({ "result": value * state.multiplier }))
    }
}

struct FailOnceHandler {
    call_count: std::sync::atomic::AtomicU32,
}

#[async_trait]
impl StepHandler<TestState> for FailOnceHandler {
    fn action_name(&self) -> &str {
        "test.fail_once"
    }

    async fn execute(
        &self,
        _inputs: serde_json::Value,
        _state: &TestState,
    ) -> Result<serde_json::Value, StepError> {
        let count = self
            .call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if count == 0 {
            Err(StepError::Internal("transient failure".into()))
        } else {
            Ok(serde_json::json!({ "recovered": true }))
        }
    }
}

struct GuardNotEmptyHandler;

#[async_trait]
impl StepHandler<TestState> for GuardNotEmptyHandler {
    fn action_name(&self) -> &str {
        "guard.not_empty"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        _state: &TestState,
    ) -> Result<serde_json::Value, StepError> {
        let value = &inputs["value"];
        let is_empty = match value {
            serde_json::Value::Array(a) => a.is_empty(),
            serde_json::Value::String(s) => s.is_empty(),
            serde_json::Value::Null => true,
            _ => false,
        };
        if is_empty {
            Err(StepError::PreconditionFailed("value is empty".into()))
        } else {
            Ok(serde_json::json!({ "ok": true }))
        }
    }
}

fn build_engine() -> WorkflowEngine<TestState> {
    let mut engine = WorkflowEngine::new();
    engine.register(AddHandler);
    engine.register(MultiplyHandler);
    engine.register(GuardNotEmptyHandler);
    engine
}

#[tokio::test]
async fn sequential_steps_with_data_flow() {
    let mut engine = build_engine();

    let yaml = r#"
name: calc
version: "1.0"
steps:
  - id: sum
    action: math.add
    inputs:
      a: "{{ inputs.x }}"
      b: "{{ inputs.y }}"
  - id: scaled
    action: math.multiply
    inputs:
      value: "{{ steps.sum.result }}"
outputs:
  answer: "{{ steps.scaled.result }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 10 };
    let result = engine
        .run("calc", serde_json::json!({ "x": 3, "y": 7 }), &state)
        .await
        .unwrap();

    assert_eq!(result.outputs["answer"], 100); // (3+7) * 10
    assert_eq!(result.steps_executed, 2);
    assert_eq!(result.steps_skipped, 0);
}

#[tokio::test]
async fn conditional_step_skipped() {
    let mut engine = build_engine();

    let yaml = r#"
name: cond-test
version: "1.0"
inputs:
  skip:
    type: bool
    required: true
steps:
  - id: always
    action: math.add
    inputs:
      a: 1
      b: 2
  - id: maybe
    action: math.multiply
    when: "{{ inputs.skip == false }}"
    inputs:
      value: "{{ steps.always.result }}"
outputs:
  sum: "{{ steps.always.result }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 5 };

    let result = engine
        .run("cond-test", serde_json::json!({ "skip": true }), &state)
        .await
        .unwrap();

    assert_eq!(result.outputs["sum"], 3);
    assert_eq!(result.steps_executed, 1);
    assert_eq!(result.steps_skipped, 1);
}

#[tokio::test]
async fn on_error_ignore_continues() {
    let mut engine = build_engine();

    let yaml = r#"
name: ignore-error
version: "1.0"
steps:
  - id: will_fail
    action: guard.not_empty
    inputs:
      value: null
    on_error: ignore
  - id: still_runs
    action: math.add
    inputs:
      a: 10
      b: 20
outputs:
  result: "{{ steps.still_runs.result }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };
    let result = engine
        .run("ignore-error", serde_json::json!({}), &state)
        .await
        .unwrap();

    assert_eq!(result.outputs["result"], 30);
    assert_eq!(result.steps_executed, 2);
}

#[tokio::test]
async fn on_error_fail_stops() {
    let mut engine = build_engine();

    let yaml = r#"
name: fail-test
version: "1.0"
steps:
  - id: will_fail
    action: guard.not_empty
    inputs:
      value: null
    on_error: fail
  - id: never_runs
    action: math.add
    inputs:
      a: 1
      b: 2
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };
    let result = engine
        .run("fail-test", serde_json::json!({}), &state)
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn retry_with_recovery() {
    let mut engine = WorkflowEngine::<TestState>::new();
    engine.register(FailOnceHandler {
        call_count: std::sync::atomic::AtomicU32::new(0),
    });

    let yaml = r#"
name: retry-test
version: "1.0"
steps:
  - id: flaky
    action: test.fail_once
    retry:
      max: 3
      backoff: fixed
      delay_ms: 10
outputs:
  recovered: "{{ steps.flaky.recovered }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };
    let result = engine
        .run("retry-test", serde_json::json!({}), &state)
        .await
        .unwrap();

    assert_eq!(result.outputs["recovered"], true);
}

#[tokio::test]
async fn input_validation_required() {
    let mut engine = build_engine();

    let yaml = r#"
name: validate-inputs
version: "1.0"
inputs:
  name:
    type: string
    required: true
steps:
  - id: noop
    action: math.add
    inputs:
      a: 1
      b: 1
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };

    let result = engine
        .run("validate-inputs", serde_json::json!({}), &state)
        .await;
    assert!(result.is_err());

    let result = engine
        .run(
            "validate-inputs",
            serde_json::json!({ "name": "Jack" }),
            &state,
        )
        .await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn input_validation_enum() {
    let mut engine = build_engine();

    let yaml = r#"
name: enum-test
version: "1.0"
inputs:
  priority:
    type: string
    enum: ["low", "high"]
steps:
  - id: noop
    action: math.add
    inputs:
      a: 1
      b: 1
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };

    let result = engine
        .run("enum-test", serde_json::json!({ "priority": "invalid" }), &state)
        .await;
    assert!(result.is_err());

    let result = engine
        .run("enum-test", serde_json::json!({ "priority": "high" }), &state)
        .await;
    assert!(result.is_ok());
}

#[test]
fn validate_unknown_action() {
    let mut engine = build_engine();

    let yaml = r#"
name: bad-workflow
version: "1.0"
steps:
  - id: step1
    action: nonexistent.handler
"#;

    engine.load_workflow(yaml).unwrap();
    let issues = engine.validate();
    assert_eq!(issues.len(), 1);
    assert!(issues[0].message.contains("nonexistent.handler"));
}

#[test]
fn validate_duplicate_step_ids() {
    let mut engine = build_engine();

    let yaml = r#"
name: dup-ids
version: "1.0"
steps:
  - id: step1
    action: math.add
    inputs:
      a: 1
      b: 2
  - id: step1
    action: math.add
    inputs:
      a: 3
      b: 4
"#;

    engine.load_workflow(yaml).unwrap();
    let issues = engine.validate();
    assert!(issues.iter().any(|i| i.message.contains("duplicate")));
}

#[tokio::test]
async fn skills_passed_to_handler() {
    let mut engine = WorkflowEngine::<TestState>::new();
    engine.register(AgentHandler);

    let yaml = r#"
name: agent-workflow
version: "1.0"
skills:
  - name: code-review
    description: "Review code quality"
  - name: web-search
    description: "Search the web"
steps:
  - id: review
    action: agent.execute
    skills: ["code-review", "web-search"]
    inputs:
      prompt: "review this code"
outputs:
  response: "{{ steps.review.response }}"
  skills_used: "{{ steps.review.skills_used }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };
    let result = engine
        .run("agent-workflow", serde_json::json!({}), &state)
        .await
        .unwrap();

    assert_eq!(
        result.outputs["response"],
        "executed with prompt: review this code"
    );

    let skills_used = result.outputs["skills_used"].as_array().unwrap();
    assert_eq!(skills_used.len(), 2);
    assert_eq!(skills_used[0]["name"], "code-review");
    assert_eq!(skills_used[1]["name"], "web-search");
}

#[tokio::test]
async fn skills_template_reference() {
    let mut engine = WorkflowEngine::<TestState>::new();
    engine.register(AgentHandler);

    let yaml = r#"
name: skill-template
version: "1.0"
skills:
  - name: playwright
    description: "Browser automation via Playwright"
steps:
  - id: run
    action: agent.execute
    skills: ["playwright"]
    inputs:
      prompt: "use {{ skills.playwright.description }}"
outputs:
  response: "{{ steps.run.response }}"
"#;

    engine.load_workflow(yaml).unwrap();
    let state = TestState { multiplier: 1 };
    let result = engine
        .run("skill-template", serde_json::json!({}), &state)
        .await
        .unwrap();

    assert_eq!(
        result.outputs["response"],
        "executed with prompt: use Browser automation via Playwright"
    );
}

#[test]
fn validate_undeclared_skill_reference() {
    let mut engine = WorkflowEngine::<TestState>::new();
    engine.register(AgentHandler);

    let yaml = r#"
name: bad-skills
version: "1.0"
skills:
  - name: code-review
steps:
  - id: run
    action: agent.execute
    skills: ["code-review", "nonexistent"]
"#;

    engine.load_workflow(yaml).unwrap();
    let issues = engine.validate();
    assert_eq!(issues.len(), 1);
    assert!(issues[0].message.contains("nonexistent"));
}

#[test]
fn get_skills_from_engine() {
    let mut engine = WorkflowEngine::<TestState>::new();
    engine.register(AgentHandler);

    let yaml = r#"
name: skill-list
version: "1.0"
skills:
  - name: git-master
    description: "Git operations"
  - name: frontend-ui-ux
    description: "UI/UX design"
steps:
  - id: noop
    action: agent.execute
    inputs:
      prompt: "hello"
"#;

    engine.load_workflow(yaml).unwrap();
    let skills = engine.get_skills("skill-list");
    assert_eq!(skills.len(), 2);
    assert_eq!(skills[0].name, "git-master");
    assert_eq!(skills[1].name, "frontend-ui-ux");
    assert_eq!(
        skills[1].description.as_deref(),
        Some("UI/UX design")
    );
}
