# workflow-engine

Generic, YAML-configured workflow execution library for Rust. Define workflows declaratively, plug in your own step handlers, and run them with any application state.

## Features

- **YAML-defined workflows** — triggers, typed inputs, sequential steps, outputs
- **Pluggable handlers** — implement `StepHandler<S>` with any app state type
- **Template expressions** — `{{ inputs.x }}`, `{{ steps.prev.result }}`, `{{ env.VAR }}`, `{{ now }}`
- **Conditional steps** — `when: "{{ inputs.priority == 'urgent' }}"`
- **Retry & timeout** — per-step retry with fixed/exponential backoff
- **Input validation** — required fields, enum constraints
- **Error control** — `on_error: fail` (default) or `on_error: ignore`
- **AI agent skills** — declare skills per-workflow, reference per-step, inject into handlers
- **Dual build** — Cargo and Buck2 (reindeer)

## Quick Start

Add to `Cargo.toml`:

```toml
[dependencies]
workflow-engine = { path = "../workflow-engine" }
async-trait = "0.1"
serde_json = "1"
tokio = { version = "1", features = ["full"] }
```

### 1. Define a Workflow (YAML)

```yaml
name: send-welcome-email
version: "1.0"
description: Send a welcome email to new users

triggers:
  - type: api
  - type: event
    name: user.created

inputs:
  user_id:
    type: string
    required: true
  email:
    type: string
    required: true
  plan:
    type: string
    enum: ["free", "pro", "enterprise"]
    default: "free"

steps:
  - id: fetch_user
    action: db.query
    inputs:
      query: "SELECT * FROM users WHERE id = $1"
      params: ["{{ inputs.user_id }}"]

  - id: render_email
    action: template.render
    inputs:
      template: "welcome"
      name: "{{ steps.fetch_user.name }}"
      plan: "{{ inputs.plan }}"

  - id: send
    action: email.send
    inputs:
      to: "{{ inputs.email }}"
      subject: "Welcome, {{ steps.fetch_user.name }}!"
      body: "{{ steps.render_email.html }}"
    retry:
      max: 3
      backoff: exponential
      delay_ms: 500
    timeout_ms: 10000

outputs:
  message_id: "{{ steps.send.message_id }}"
  sent_at: "{{ now }}"
```

### 2. Implement Step Handlers

```rust
use async_trait::async_trait;
use workflow_engine::{StepHandler, StepError};

struct AppState {
    db: DatabasePool,
    mailer: MailClient,
}

struct DbQueryHandler;

#[async_trait]
impl StepHandler<AppState> for DbQueryHandler {
    fn action_name(&self) -> &str {
        "db.query"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        state: &AppState,
    ) -> Result<serde_json::Value, StepError> {
        let query = inputs["query"].as_str()
            .ok_or_else(|| StepError::InvalidInput("missing query".into()))?;
        let row = state.db.query_one(query).await
            .map_err(|e| StepError::ExternalService(e.to_string()))?;
        Ok(serde_json::json!({
            "name": row.get::<String>("name"),
            "email": row.get::<String>("email"),
        }))
    }
}

struct EmailSendHandler;

#[async_trait]
impl StepHandler<AppState> for EmailSendHandler {
    fn action_name(&self) -> &str {
        "email.send"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        state: &AppState,
    ) -> Result<serde_json::Value, StepError> {
        let to = inputs["to"].as_str().unwrap_or_default();
        let subject = inputs["subject"].as_str().unwrap_or_default();
        let body = inputs["body"].as_str().unwrap_or_default();

        let msg_id = state.mailer.send(to, subject, body).await
            .map_err(|e| StepError::ExternalService(e.to_string()))?;

        Ok(serde_json::json!({ "message_id": msg_id }))
    }
}
```

### 3. Wire It Up and Run

```rust
use workflow_engine::WorkflowEngine;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut engine = WorkflowEngine::new();

    // Register handlers
    engine.register(DbQueryHandler);
    engine.register(EmailSendHandler);
    engine.register(TemplateRenderHandler);

    // Load workflows from YAML
    engine.load_workflow(include_str!("../workflows/send-welcome-email.yaml"))?;

    // Or load all YAML files from a directory
    engine.load_from_dir(std::path::Path::new("./workflows"))?;

    // Validate all workflows have registered handlers
    let issues = engine.validate();
    if !issues.is_empty() {
        for issue in &issues {
            eprintln!("validation: {issue}");
        }
    }

    // Run
    let state = AppState { db: pool, mailer: client };
    let result = engine.run(
        "send-welcome-email",
        serde_json::json!({
            "user_id": "usr_42",
            "email": "jack@example.com",
            "plan": "pro"
        }),
        &state,
    ).await?;

    println!("outputs: {}", result.outputs);
    println!("steps executed: {}, skipped: {}", result.steps_executed, result.steps_skipped);
    Ok(())
}
```

## YAML Schema Reference

### Top-Level

| Field         | Type                | Required | Description                        |
|---------------|---------------------|----------|------------------------------------|
| `name`        | string              | yes      | Unique workflow identifier         |
| `version`     | string              | yes      | Semver version                     |
| `description` | string              | no       | Human-readable description         |
| `triggers`    | list\<Trigger\>     | no       | How this workflow can be invoked   |
| `skills`      | list\<SkillDef\>    | no       | AI agent skills available          |
| `inputs`      | map\<InputDef\>     | no       | Declared input parameters          |
| `steps`       | list\<StepDef\>     | yes      | Ordered execution steps            |
| `outputs`     | map\<string\>       | no       | Template expressions for results   |

### Trigger

```yaml
triggers:
  - type: api                      # HTTP endpoint
  - type: schedule
    cron: "0 9 * * MON"            # Cron expression
  - type: event
    name: user.created             # Event name
```

### SkillDef

Declare AI agent skills at the workflow level. Steps can reference which skills they need.

```yaml
skills:
  - name: code-review
    description: "Review code for quality and best practices"
  - name: web-search
    description: "Search the web for information"
  - name: playwright
    description: "Browser automation via Playwright"
```

### InputDef

```yaml
inputs:
  user_id:
    type: string        # string | int | float | bool | json
    required: true
    description: "Target user ID"
  priority:
    type: string
    enum: ["low", "medium", "high"]
    default: "medium"
```

### StepDef

```yaml
steps:
  - id: step_name           # Unique within workflow
    action: namespace.verb   # Maps to StepHandler::action_name()
    inputs:                  # Key-value, supports templates
      key: "{{ inputs.x }}"
    skills: ["code-review"]  # Optional — which skills this step needs
    when: "{{ expr }}"       # Optional condition (skips if false)
    retry:                   # Optional retry policy
      max: 3
      backoff: fixed         # fixed | exponential
      delay_ms: 1000
    timeout_ms: 5000         # Optional per-step timeout
    on_error: fail           # fail (default) | ignore
```

When a step declares `skills`, the engine injects a `__skills__` array into the handler's inputs containing the full skill definitions. Handlers can read this to configure AI agent behavior.

## AI Agent Workflow Example

```yaml
name: code-review-agent
version: "1.0"
description: AI agent that reviews code and creates a PR summary

skills:
  - name: code-review
    description: "Analyze code for bugs, style issues, and best practices"
  - name: git-master
    description: "Git operations including diff, blame, and log"

inputs:
  repo:
    type: string
    required: true
  branch:
    type: string
    required: true

steps:
  - id: diff
    action: git.diff
    skills: ["git-master"]
    inputs:
      repo: "{{ inputs.repo }}"
      branch: "{{ inputs.branch }}"

  - id: review
    action: agent.execute
    skills: ["code-review"]
    inputs:
      prompt: "Review the following diff:\n{{ steps.diff.content }}"
    retry:
      max: 2
      backoff: fixed
      delay_ms: 3000

  - id: summary
    action: agent.execute
    skills: ["code-review", "git-master"]
    inputs:
      prompt: "Write a PR summary based on: {{ steps.review.response }}"

outputs:
  review: "{{ steps.review.response }}"
  summary: "{{ steps.summary.response }}"
```

### Handler Reading Skills

```rust
#[async_trait]
impl StepHandler<AppState> for AgentExecuteHandler {
    fn action_name(&self) -> &str {
        "agent.execute"
    }

    async fn execute(
        &self,
        inputs: serde_json::Value,
        state: &AppState,
    ) -> Result<serde_json::Value, StepError> {
        let prompt = inputs["prompt"].as_str().unwrap_or_default();

        // Skills are injected as __skills__ by the engine
        let skills = inputs["__skills__"].as_array();
        let skill_names: Vec<&str> = skills
            .map(|arr| arr.iter().filter_map(|s| s["name"].as_str()).collect())
            .unwrap_or_default();

        // Configure the AI agent based on declared skills
        let response = state.llm
            .chat(prompt)
            .with_tools(&skill_names)
            .send()
            .await
            .map_err(|e| StepError::ExternalService(e.to_string()))?;

        Ok(serde_json::json!({ "response": response.text }))
    }
}
```

## Template Expressions

Templates use `{{ expr }}` syntax. A pure template (`"{{ expr }}"`) preserves the resolved JSON type. Mixed strings (`"Hello {{ inputs.name }}"`) produce string output.

### Paths

| Expression                      | Resolves To                          |
|---------------------------------|--------------------------------------|
| `{{ inputs.field }}`            | Workflow input value                 |
| `{{ inputs.nested.key }}`       | Nested input value                   |
| `{{ steps.step_id.field }}`     | Output from a previous step          |
| `{{ skills.name }}`             | Full skill object (name + desc)      |
| `{{ skills.name.description }}` | Skill description string             |
| `{{ env.HOME }}`                | Environment variable (`$HOME`)       |
| `{{ now }}`                     | Current UTC timestamp (RFC 3339)     |

### Conditions

Used in `when` fields. Returns boolean.

```yaml
# Equality check
when: "{{ inputs.priority == 'urgent' }}"

# Inequality
when: "{{ inputs.count != 0 }}"

# Numeric comparison
when: "{{ steps.check.score > 80 }}"

# Truthy check (non-null, non-false, non-empty)
when: "{{ steps.validate.ok }}"
```

### Type Preservation

```yaml
# Pure template — preserves number type
inputs:
  value: "{{ steps.sum.result }}"    # -> 42 (number)

# Mixed template — always produces string
inputs:
  msg: "count is {{ steps.sum.result }}"  # -> "count is 42" (string)
```

## Error Handling

### StepError Variants

Handlers return `StepError` to signal failures:

```rust
StepError::InvalidInput("missing field: name".into())
StepError::PreconditionFailed("user not found".into())
StepError::ExternalService("SMTP timeout".into())
StepError::Internal("unexpected state".into())
StepError::Other(boxed_error)
```

### Per-Step Error Policy

```yaml
steps:
  - id: optional_step
    action: analytics.track
    inputs: { event: "signup" }
    on_error: ignore       # workflow continues even if this fails

  - id: critical_step
    action: billing.charge
    inputs: { amount: 99 }
    on_error: fail          # default — stops workflow on failure
```

### Retry

```yaml
retry:
  max: 5                # Total attempts (not retries)
  backoff: exponential  # fixed: always delay_ms, exponential: delay_ms * 2^(attempt-1)
  delay_ms: 200         # Base delay between attempts
```

## Validation

Call `engine.validate()` after loading workflows to catch issues before runtime:

```rust
let issues = engine.validate();
for issue in &issues {
    eprintln!("{issue}");
    // [my-workflow::step1] unknown action: nonexistent.handler
    // [my-workflow] workflow has no steps
    // [my-workflow::step2] duplicate step id: step2
}
```

Checks performed:
- Workflows have at least one step
- No duplicate step IDs within a workflow
- All step actions map to a registered handler

## Build

### Cargo

```bash
cargo build
cargo test
```

### Buck2

Requires [buck2](https://buck2.build/) and [reindeer](https://github.com/facebookincubator/reindeer).

```bash
# First time setup (installs buck2, reindeer, vendors deps)
./setup-buck2.sh

# Build and test
buck2 build //:workflow-engine
buck2 test //...
```

## API Summary

```rust
// Create engine with your app state type
let mut engine = WorkflowEngine::<MyState>::new();

// Register step handlers
engine.register(MyHandler);

// Load workflows
engine.load_workflow(yaml_str)?;              // single YAML string
engine.load_from_dir(Path::new("./flows"))?;  // all .yaml/.yml in directory

// Validate
let issues = engine.validate();               // Vec<ValidationIssue>

// Inspect
engine.workflow_names();                      // Vec<&str>
engine.get_workflow("name");                  // Option<&WorkflowDef>
engine.get_skills("name");                    // Vec<&SkillDef>

// Execute
let result = engine.run("name", json!({"key": "val"}), &state).await?;
result.outputs        // serde_json::Value
result.steps_executed // usize
result.steps_skipped  // usize
```

## License

MIT
