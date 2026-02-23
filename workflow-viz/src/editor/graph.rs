use egui::Ui;
use egui_snarl::ui::{PinInfo, SnarlPin, SnarlStyle, SnarlViewer, SnarlWidget};
use egui_snarl::{InPin, NodeId, OutPin, Snarl};

use super::node::WorkflowNode;

pub struct WorkflowEditor {
    pub snarl: Snarl<WorkflowNode>,
    pub style: SnarlStyle,
    viewer: WorkflowViewer,
}

impl Default for WorkflowEditor {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkflowEditor {
    pub fn new() -> Self {
        Self {
            snarl: Snarl::new(),
            style: default_style(),
            viewer: WorkflowViewer,
        }
    }

    pub fn with_style(mut self, style: SnarlStyle) -> Self {
        self.style = style;
        self
    }

    pub fn add_node(&mut self, pos: egui::Pos2, node: WorkflowNode) -> NodeId {
        self.snarl.insert_node(pos, node)
    }

    pub fn remove_node(&mut self, id: NodeId) {
        self.snarl.remove_node(id);
    }

    pub fn connect(
        &mut self,
        from_node: NodeId,
        from_output: usize,
        to_node: NodeId,
        to_input: usize,
    ) {
        use egui_snarl::{InPinId, OutPinId};
        self.snarl.connect(
            OutPinId {
                node: from_node,
                output: from_output,
            },
            InPinId {
                node: to_node,
                input: to_input,
            },
        );
    }

    pub fn show(&mut self, id: impl std::hash::Hash, ui: &mut Ui) {
        SnarlWidget::new()
            .id(egui::Id::new(id))
            .style(self.style.clone())
            .show(&mut self.snarl, &mut self.viewer, ui);
    }

    pub fn node_ids(&self) -> Vec<NodeId> {
        self.snarl.node_ids().map(|(id, _)| id).collect()
    }

    pub fn node(&self, id: NodeId) -> Option<&WorkflowNode> {
        self.snarl.get_node(id)
    }

    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut WorkflowNode> {
        self.snarl.get_node_mut(id)
    }
}

struct WorkflowViewer;

impl SnarlViewer<WorkflowNode> for WorkflowViewer {
    fn title(&mut self, node: &WorkflowNode) -> String {
        node.label.clone()
    }

    fn inputs(&mut self, node: &WorkflowNode) -> usize {
        node.inputs.len()
    }

    fn outputs(&mut self, node: &WorkflowNode) -> usize {
        node.outputs.len()
    }

    fn show_input(
        &mut self,
        pin: &InPin,
        ui: &mut Ui,
        snarl: &mut Snarl<WorkflowNode>,
    ) -> impl SnarlPin + 'static {
        let node = &snarl[pin.id.node];
        let label = node
            .inputs
            .get(pin.id.input)
            .map(|p| p.name.as_str())
            .unwrap_or("?");
        let color = node.input_pin_color(pin.id.input);

        ui.label(label);
        PinInfo::circle().with_fill(color)
    }

    fn show_output(
        &mut self,
        pin: &OutPin,
        ui: &mut Ui,
        snarl: &mut Snarl<WorkflowNode>,
    ) -> impl SnarlPin + 'static {
        let node = &snarl[pin.id.node];
        let label = node
            .outputs
            .get(pin.id.output)
            .map(|p| p.name.as_str())
            .unwrap_or("?");
        let color = node.output_pin_color(pin.id.output);

        ui.label(label);
        PinInfo::circle().with_fill(color)
    }

    fn has_graph_menu(&mut self, _pos: egui::Pos2, _snarl: &mut Snarl<WorkflowNode>) -> bool {
        true
    }

    fn show_graph_menu(&mut self, pos: egui::Pos2, ui: &mut Ui, snarl: &mut Snarl<WorkflowNode>) {
        ui.label("Add Node");
        ui.separator();

        if ui.button("Step").clicked() {
            snarl.insert_node(pos, WorkflowNode::step("action.name", "New Step"));
            ui.close();
        }
        if ui.button("Input").clicked() {
            snarl.insert_node(pos, WorkflowNode::input("Input"));
            ui.close();
        }
        if ui.button("Output").clicked() {
            snarl.insert_node(pos, WorkflowNode::output("Output"));
            ui.close();
        }
        if ui.button("Condition").clicked() {
            snarl.insert_node(
                pos,
                WorkflowNode::condition("{{ inputs.x == true }}", "Condition"),
            );
            ui.close();
        }
    }

    fn has_node_menu(&mut self, _node: &WorkflowNode) -> bool {
        true
    }

    fn show_node_menu(
        &mut self,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        ui: &mut Ui,
        snarl: &mut Snarl<WorkflowNode>,
    ) {
        if ui.button("Delete").clicked() {
            snarl.remove_node(node);
            ui.close();
        }
    }

    fn connect(&mut self, from: &OutPin, to: &InPin, snarl: &mut Snarl<WorkflowNode>) {
        let from_node = &snarl[from.id.node];
        let to_node = &snarl[to.id.node];

        let from_type = from_node.outputs.get(from.id.output).map(|p| &p.port_type);
        let to_type = to_node.inputs.get(to.id.input).map(|p| &p.port_type);

        let compatible = match (from_type, to_type) {
            (Some(a), Some(b)) => a.compatible_with(b),
            _ => false,
        };

        if compatible {
            for &remote in &to.remotes {
                snarl.disconnect(remote, to.id);
            }
            snarl.connect(from.id, to.id);
        }
    }

    fn header_frame(
        &mut self,
        frame: egui::Frame,
        node: NodeId,
        _inputs: &[InPin],
        _outputs: &[OutPin],
        snarl: &Snarl<WorkflowNode>,
    ) -> egui::Frame {
        let color = snarl[node].titlebar_color();
        frame.fill(color)
    }
}

fn default_style() -> SnarlStyle {
    SnarlStyle {
        collapsible: Some(true),
        ..SnarlStyle::new()
    }
}
