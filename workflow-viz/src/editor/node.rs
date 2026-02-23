use super::types::{PortDef, PortType};

#[derive(Clone, Debug)]
pub struct WorkflowNode {
    pub kind: NodeKind,
    pub label: String,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub properties: Vec<NodeProperty>,
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    Step { action: String },
    Input,
    Output,
    Condition { expression: String },
}

#[derive(Clone, Debug)]
pub struct NodeProperty {
    pub key: String,
    pub value: PropertyValue,
}

#[derive(Clone, Debug)]
pub enum PropertyValue {
    Text(String),
    Number(f64),
    Bool(bool),
}

impl WorkflowNode {
    pub fn step(action: impl Into<String>, label: impl Into<String>) -> Self {
        let action = action.into();
        Self {
            kind: NodeKind::Step { action },
            label: label.into(),
            inputs: vec![PortDef::trigger("trigger"), PortDef::json("inputs")],
            outputs: vec![PortDef::trigger("next"), PortDef::json("result")],
            properties: Vec::new(),
        }
    }

    pub fn input(label: impl Into<String>) -> Self {
        Self {
            kind: NodeKind::Input,
            label: label.into(),
            inputs: Vec::new(),
            outputs: vec![PortDef::json("value")],
            properties: Vec::new(),
        }
    }

    pub fn output(label: impl Into<String>) -> Self {
        Self {
            kind: NodeKind::Output,
            label: label.into(),
            inputs: vec![PortDef::json("value")],
            outputs: Vec::new(),
            properties: Vec::new(),
        }
    }

    pub fn condition(expression: impl Into<String>, label: impl Into<String>) -> Self {
        let expression = expression.into();
        Self {
            kind: NodeKind::Condition { expression },
            label: label.into(),
            inputs: vec![PortDef::trigger("trigger"), PortDef::json("context")],
            outputs: vec![PortDef::trigger("true"), PortDef::trigger("false")],
            properties: Vec::new(),
        }
    }

    pub fn with_input(mut self, port: PortDef) -> Self {
        self.inputs.push(port);
        self
    }

    pub fn with_output(mut self, port: PortDef) -> Self {
        self.outputs.push(port);
        self
    }

    pub fn with_property(mut self, key: impl Into<String>, value: PropertyValue) -> Self {
        self.properties.push(NodeProperty {
            key: key.into(),
            value,
        });
        self
    }

    pub fn titlebar_color(&self) -> egui::Color32 {
        match &self.kind {
            NodeKind::Step { .. } => egui::Color32::from_rgb(60, 100, 160),
            NodeKind::Input => egui::Color32::from_rgb(60, 140, 80),
            NodeKind::Output => egui::Color32::from_rgb(160, 80, 60),
            NodeKind::Condition { .. } => egui::Color32::from_rgb(160, 140, 40),
        }
    }

    pub fn input_pin_color(&self, index: usize) -> egui::Color32 {
        self.inputs
            .get(index)
            .map(|p| p.port_type.color())
            .unwrap_or(PortType::Any.color())
    }

    pub fn output_pin_color(&self, index: usize) -> egui::Color32 {
        self.outputs
            .get(index)
            .map(|p| p.port_type.color())
            .unwrap_or(PortType::Any.color())
    }
}
