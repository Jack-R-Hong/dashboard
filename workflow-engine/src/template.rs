use std::collections::HashMap;

use crate::error::WorkflowError;

#[derive(Debug)]
pub struct TemplateEngine {
    inputs: serde_json::Value,
    step_outputs: HashMap<String, serde_json::Value>,
    skills: HashMap<String, serde_json::Value>,
    env_vars: HashMap<String, String>,
}

impl TemplateEngine {
    pub fn new(inputs: serde_json::Value) -> Self {
        let env_vars: HashMap<String, String> = std::env::vars().collect();
        Self {
            inputs,
            step_outputs: HashMap::new(),
            skills: HashMap::new(),
            env_vars,
        }
    }

    pub fn set_skills(&mut self, skills: &[crate::model::SkillDef]) {
        for skill in skills {
            self.skills.insert(
                skill.name.clone(),
                serde_json::json!({
                    "name": skill.name,
                    "description": skill.description,
                }),
            );
        }
    }

    pub fn store_output(&mut self, step_id: &str, output: serde_json::Value) {
        self.step_outputs.insert(step_id.to_string(), output);
    }

    pub fn resolve_value(
        &self,
        value: &serde_json::Value,
        step_id: &str,
    ) -> Result<serde_json::Value, WorkflowError> {
        match value {
            serde_json::Value::String(s) => self.resolve_string(s, step_id),
            serde_json::Value::Object(map) => {
                let mut resolved = serde_json::Map::new();
                for (k, v) in map {
                    resolved.insert(k.clone(), self.resolve_value(v, step_id)?);
                }
                Ok(serde_json::Value::Object(resolved))
            }
            serde_json::Value::Array(arr) => {
                let resolved: Result<Vec<_>, _> =
                    arr.iter().map(|v| self.resolve_value(v, step_id)).collect();
                Ok(serde_json::Value::Array(resolved?))
            }
            other => Ok(other.clone()),
        }
    }

    pub fn resolve_inputs(
        &self,
        inputs: &HashMap<String, serde_json::Value>,
        step_id: &str,
    ) -> Result<serde_json::Value, WorkflowError> {
        let mut resolved = serde_json::Map::new();
        for (k, v) in inputs {
            resolved.insert(k.clone(), self.resolve_value(v, step_id)?);
        }
        Ok(serde_json::Value::Object(resolved))
    }

    pub fn resolve_outputs(
        &self,
        output_templates: &HashMap<String, String>,
        step_id: &str,
    ) -> Result<serde_json::Value, WorkflowError> {
        let mut resolved = serde_json::Map::new();
        for (k, tmpl) in output_templates {
            resolved.insert(k.clone(), self.resolve_string(tmpl, step_id)?);
        }
        Ok(serde_json::Value::Object(resolved))
    }

    pub fn eval_condition(&self, expr: &str, step_id: &str) -> Result<bool, WorkflowError> {
        let trimmed = expr.trim();

        // {{ steps.x.field == value }}
        if let Some(inner) = extract_template_inner(trimmed) {
            if let Some((lhs, op, rhs)) = parse_comparison(inner) {
                let lhs_val = self.resolve_path(&lhs, step_id)?;
                let rhs_val = parse_literal(&rhs);
                return Ok(compare(&lhs_val, &rhs_val, &op));
            }

            // {{ steps.x.field }} — truthy check
            let val = self.resolve_path(inner, step_id)?;
            return Ok(is_truthy(&val));
        }

        Err(WorkflowError::TemplateError {
            step_id: step_id.to_string(),
            message: format!("invalid condition: {expr}"),
        })
    }

    fn resolve_string(&self, s: &str, step_id: &str) -> Result<serde_json::Value, WorkflowError> {
        // Pure template: "{{ expr }}" → return resolved value directly (preserves type)
        if let Some(inner) = extract_template_inner(s.trim()) {
            if inner == "now" {
                return Ok(serde_json::Value::String(chrono::Utc::now().to_rfc3339()));
            }
            return self.resolve_path(inner, step_id);
        }

        // Mixed string with embedded templates: "prefix {{ expr }} suffix"
        let result = resolve_inline_templates(s, |expr| {
            if expr == "now" {
                return Ok(chrono::Utc::now().to_rfc3339());
            }
            let val = self.resolve_path(expr, step_id)?;
            Ok(json_to_string(&val))
        })?;

        Ok(serde_json::Value::String(result))
    }

    fn resolve_path(&self, path: &str, step_id: &str) -> Result<serde_json::Value, WorkflowError> {
        let parts: Vec<&str> = path.trim().split('.').collect();

        match parts.first() {
            Some(&"inputs") => {
                let json_path = &parts[1..];
                navigate_json(&self.inputs, json_path).ok_or_else(|| WorkflowError::TemplateError {
                    step_id: step_id.to_string(),
                    message: format!("input path not found: {path}"),
                })
            }
            Some(&"steps") if parts.len() >= 3 => {
                let target_step = parts[1];
                let json_path = &parts[2..];
                let output = self.step_outputs.get(target_step).ok_or_else(|| {
                    WorkflowError::TemplateError {
                        step_id: step_id.to_string(),
                        message: format!("step `{target_step}` has no output yet"),
                    }
                })?;
                navigate_json(output, json_path).ok_or_else(|| WorkflowError::TemplateError {
                    step_id: step_id.to_string(),
                    message: format!("output path not found: {path}"),
                })
            }
            Some(&"skills") if parts.len() >= 2 => {
                let skill_name = parts[1];
                let skill =
                    self.skills
                        .get(skill_name)
                        .ok_or_else(|| WorkflowError::TemplateError {
                            step_id: step_id.to_string(),
                            message: format!("skill not found: {skill_name}"),
                        })?;
                if parts.len() == 2 {
                    Ok(skill.clone())
                } else {
                    let json_path = &parts[2..];
                    navigate_json(skill, json_path).ok_or_else(|| WorkflowError::TemplateError {
                        step_id: step_id.to_string(),
                        message: format!("skill path not found: {path}"),
                    })
                }
            }
            Some(&"env") if parts.len() == 2 => {
                let var = parts[1];
                Ok(self
                    .env_vars
                    .get(var)
                    .map(|v| serde_json::Value::String(v.clone()))
                    .unwrap_or(serde_json::Value::Null))
            }
            Some(&"workflow") => Ok(serde_json::Value::Null),
            _ => Err(WorkflowError::TemplateError {
                step_id: step_id.to_string(),
                message: format!("unknown template path: {path}"),
            }),
        }
    }
}

fn extract_template_inner(s: &str) -> Option<&str> {
    let s = s.trim();
    if s.starts_with("{{") && s.ends_with("}}") {
        let inner = &s[2..s.len() - 2].trim();
        // Ensure no other {{ }} inside (pure template)
        if !inner.contains("{{") {
            return Some(inner);
        }
    }
    None
}

fn resolve_inline_templates(
    s: &str,
    resolver: impl Fn(&str) -> Result<String, WorkflowError>,
) -> Result<String, WorkflowError> {
    let mut result = String::new();
    let mut rest = s;

    while let Some(start) = rest.find("{{") {
        result.push_str(&rest[..start]);
        let after_open = &rest[start + 2..];
        let end = after_open
            .find("}}")
            .ok_or_else(|| WorkflowError::TemplateError {
                step_id: String::new(),
                message: format!("unclosed template in: {s}"),
            })?;
        let expr = after_open[..end].trim();
        result.push_str(&resolver(expr)?);
        rest = &after_open[end + 2..];
    }
    result.push_str(rest);
    Ok(result)
}

fn navigate_json(value: &serde_json::Value, path: &[&str]) -> Option<serde_json::Value> {
    let mut current = value;
    for &segment in path {
        match current {
            serde_json::Value::Object(map) => {
                current = map.get(segment)?;
            }
            serde_json::Value::Array(arr) => {
                let idx: usize = segment.parse().ok()?;
                current = arr.get(idx)?;
            }
            _ => return None,
        }
    }
    Some(current.clone())
}

fn parse_comparison(expr: &str) -> Option<(String, String, String)> {
    for op in ["==", "!=", ">=", "<=", ">", "<"] {
        if let Some(pos) = expr.find(op) {
            let lhs = expr[..pos].trim().to_string();
            let rhs = expr[pos + op.len()..].trim().to_string();
            return Some((lhs, op.to_string(), rhs));
        }
    }
    None
}

fn parse_literal(s: &str) -> serde_json::Value {
    let s = s.trim().trim_matches('\'').trim_matches('"');
    if s == "true" {
        return serde_json::Value::Bool(true);
    }
    if s == "false" {
        return serde_json::Value::Bool(false);
    }
    if s == "null" {
        return serde_json::Value::Null;
    }
    if let Ok(n) = s.parse::<i64>() {
        return serde_json::Value::Number(n.into());
    }
    if let Ok(n) = s.parse::<f64>() {
        if let Some(num) = serde_json::Number::from_f64(n) {
            return serde_json::Value::Number(num);
        }
    }
    serde_json::Value::String(s.to_string())
}

fn compare(lhs: &serde_json::Value, rhs: &serde_json::Value, op: &str) -> bool {
    match op {
        "==" => lhs == rhs,
        "!=" => lhs != rhs,
        ">" | ">=" | "<" | "<=" => {
            let l = as_f64(lhs);
            let r = as_f64(rhs);
            match (l, r) {
                (Some(l), Some(r)) => match op {
                    ">" => l > r,
                    ">=" => l >= r,
                    "<" => l < r,
                    "<=" => l <= r,
                    _ => false,
                },
                _ => false,
            }
        }
        _ => false,
    }
}

fn as_f64(v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        _ => None,
    }
}

fn is_truthy(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().map_or(false, |f| f != 0.0),
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(a) => !a.is_empty(),
        serde_json::Value::Object(m) => !m.is_empty(),
    }
}

fn json_to_string(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_input_path() {
        let engine = TemplateEngine::new(serde_json::json!({
            "message": "hello",
            "nested": { "key": 42 }
        }));

        let val = engine.resolve_path("inputs.message", "test").unwrap();
        assert_eq!(val, serde_json::json!("hello"));

        let val = engine.resolve_path("inputs.nested.key", "test").unwrap();
        assert_eq!(val, serde_json::json!(42));
    }

    #[test]
    fn resolve_step_output() {
        let mut engine = TemplateEngine::new(serde_json::json!({}));
        engine.store_output("step1", serde_json::json!({ "count": 5 }));

        let val = engine.resolve_path("steps.step1.count", "test").unwrap();
        assert_eq!(val, serde_json::json!(5));
    }

    #[test]
    fn eval_equality_condition() {
        let engine = TemplateEngine::new(serde_json::json!({ "priority": "urgent" }));
        assert!(engine
            .eval_condition("{{ inputs.priority == 'urgent' }}", "t")
            .unwrap());
        assert!(!engine
            .eval_condition("{{ inputs.priority == 'low' }}", "t")
            .unwrap());
    }

    #[test]
    fn eval_truthy_condition() {
        let mut engine = TemplateEngine::new(serde_json::json!({}));
        engine.store_output("check", serde_json::json!({ "ok": true }));
        assert!(engine.eval_condition("{{ steps.check.ok }}", "t").unwrap());

        engine.store_output("check", serde_json::json!({ "ok": false }));
        assert!(!engine.eval_condition("{{ steps.check.ok }}", "t").unwrap());
    }

    #[test]
    fn inline_template_mixed() {
        let engine = TemplateEngine::new(serde_json::json!({ "name": "Jack" }));
        let result = engine
            .resolve_string("Hello {{ inputs.name }}!", "t")
            .unwrap();
        assert_eq!(result, serde_json::json!("Hello Jack!"));
    }

    #[test]
    fn pure_template_preserves_type() {
        let mut engine = TemplateEngine::new(serde_json::json!({}));
        engine.store_output("s1", serde_json::json!({ "count": 42 }));
        let result = engine.resolve_string("{{ steps.s1.count }}", "t").unwrap();
        assert_eq!(result, serde_json::json!(42));
    }
}
