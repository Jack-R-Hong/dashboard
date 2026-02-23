use crate::editor::{NodeKind, PortDef, WorkflowNode};
use workflow_engine::model::{StepDef, WorkflowDef};

pub fn workflow_to_nodes(def: &WorkflowDef) -> Vec<(egui::Pos2, WorkflowNode)> {
    let mut nodes = Vec::new();
    let x_start = 100.0;
    let y_spacing = 150.0;

    if !def.inputs.is_empty() {
        let mut input_node = WorkflowNode::input("Workflow Inputs");
        input_node.outputs.clear();
        for name in def.inputs.keys() {
            input_node.outputs.push(PortDef::json(name));
        }
        nodes.push((egui::pos2(x_start, 50.0), input_node));
    }

    for (idx, step) in def.steps.iter().enumerate() {
        let y = 50.0 + ((idx + 1) as f32) * y_spacing;
        let node = step_to_node(step);
        nodes.push((egui::pos2(x_start + 250.0, y), node));
    }

    if !def.outputs.is_empty() {
        let y = 50.0 + ((def.steps.len() + 1) as f32) * y_spacing;
        let mut output_node = WorkflowNode::output("Workflow Outputs");
        output_node.inputs.clear();
        for name in def.outputs.keys() {
            output_node.inputs.push(PortDef::json(name));
        }
        nodes.push((egui::pos2(x_start + 250.0, y), output_node));
    }

    nodes
}

fn step_to_node(step: &StepDef) -> WorkflowNode {
    let mut node = WorkflowNode::step(&step.action, &step.id);

    node.inputs.clear();
    node.inputs.push(PortDef::trigger("trigger"));
    for name in step.inputs.keys() {
        node.inputs.push(PortDef::json(name));
    }

    node.outputs.clear();
    node.outputs.push(PortDef::trigger("next"));
    node.outputs.push(PortDef::json("result"));

    if step.when.is_some() {
        node = node.with_property(
            "when",
            crate::editor::PropertyValue::Text(step.when.clone().unwrap_or_default()),
        );
    }

    node
}

pub fn nodes_to_step_ids(nodes: &[(egui::Pos2, WorkflowNode)]) -> Vec<String> {
    nodes
        .iter()
        .filter_map(|(_, node)| match &node.kind {
            NodeKind::Step { action } => Some(action.clone()),
            _ => None,
        })
        .collect()
}
