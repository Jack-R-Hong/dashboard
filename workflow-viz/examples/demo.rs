use eframe::App;
use egui::Color32;
use workflow_viz::charts::{BarChart, ChartConfig, DataPoint, LineChart, ScatterPlot, Series};
use workflow_viz::editor::{WorkflowEditor, WorkflowNode};

struct DemoApp {
    editor: WorkflowEditor,
    show_charts: bool,
}

impl DemoApp {
    fn new() -> Self {
        let mut editor = WorkflowEditor::new();

        let input_id = editor.add_node(egui::pos2(50.0, 100.0), WorkflowNode::input("User Input"));
        let step1_id = editor.add_node(
            egui::pos2(300.0, 50.0),
            WorkflowNode::step("db.query", "Fetch User"),
        );
        let step2_id = editor.add_node(
            egui::pos2(300.0, 250.0),
            WorkflowNode::step("email.send", "Send Email"),
        );
        let output_id = editor.add_node(egui::pos2(550.0, 150.0), WorkflowNode::output("Result"));

        editor.connect(input_id, 0, step1_id, 1);
        editor.connect(step1_id, 0, step2_id, 0);
        editor.connect(step2_id, 1, output_id, 0);

        Self {
            editor,
            show_charts: true,
        }
    }
}

impl App for DemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("workflow-viz demo");
                ui.separator();
                ui.toggle_value(&mut self.show_charts, "Charts");
            });
        });

        if self.show_charts {
            egui::SidePanel::right("charts")
                .default_width(420.0)
                .show(ctx, |ui| {
                    ui.heading("Charts");
                    ui.separator();
                    show_charts(ui);
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            self.editor.show("workflow-editor", ui);
        });
    }
}

fn show_charts(ui: &mut egui::Ui) {
    let sin_data: Vec<DataPoint> = (0..100)
        .map(|i| {
            let x = i as f64 * 0.1;
            DataPoint::new(x, x.sin())
        })
        .collect();

    let cos_data: Vec<DataPoint> = (0..100)
        .map(|i| {
            let x = i as f64 * 0.1;
            DataPoint::new(x, x.cos())
        })
        .collect();

    LineChart::new(
        ChartConfig::default()
            .title("Line Chart")
            .size(400.0, 200.0),
    )
    .series(
        Series::new("sin(x)")
            .points(sin_data)
            .color(Color32::LIGHT_BLUE),
    )
    .series(
        Series::new("cos(x)")
            .points(cos_data)
            .color(Color32::LIGHT_RED),
    )
    .show(ui);

    ui.separator();

    let bar_data: Vec<DataPoint> = (0..5)
        .map(|i| DataPoint::new(i as f64, (i as f64 + 1.0) * 10.0))
        .collect();

    BarChart::new(ChartConfig::default().title("Bar Chart").size(400.0, 200.0))
        .series(
            Series::new("Values")
                .points(bar_data)
                .color(Color32::LIGHT_GREEN),
        )
        .show(ui);

    ui.separator();

    let scatter_data: Vec<DataPoint> = (0..50)
        .map(|i| {
            let x = (i as f64 * 0.13).sin() * 5.0 + 5.0;
            let y = (i as f64 * 0.17).cos() * 3.0 + 5.0;
            DataPoint::new(x, y)
        })
        .collect();

    ScatterPlot::new(
        ChartConfig::default()
            .title("Scatter Plot")
            .size(400.0, 200.0),
    )
    .series(
        Series::new("Points")
            .points(scatter_data)
            .color(Color32::YELLOW),
    )
    .show(ui);
}

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "workflow-viz demo",
        eframe::NativeOptions::default(),
        Box::new(|_| Ok(Box::new(DemoApp::new()))),
    )
}
