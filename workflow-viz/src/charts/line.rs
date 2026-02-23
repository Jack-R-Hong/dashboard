use egui::Ui;
use egui_plot::{Legend, Line, Plot, PlotPoints};

use super::types::{ChartConfig, Series};

pub struct LineChart {
    config: ChartConfig,
    series: Vec<Series>,
}

impl LineChart {
    pub fn new(config: ChartConfig) -> Self {
        Self {
            config,
            series: Vec::new(),
        }
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    pub fn show(&self, ui: &mut Ui) {
        let mut plot = Plot::new(&self.config.title)
            .width(self.config.width)
            .height(self.config.height)
            .allow_zoom(self.config.allow_zoom)
            .allow_drag(self.config.allow_drag)
            .x_axis_label(&self.config.x_label)
            .y_axis_label(&self.config.y_label);

        if self.config.show_legend {
            plot = plot.legend(Legend::default());
        }

        plot.show(ui, |plot_ui| {
            for s in &self.series {
                let points: PlotPoints = s.points.iter().map(|p| [p.x, p.y]).collect();
                let line = Line::new(&s.label, points).color(s.color).width(s.width);
                plot_ui.line(line);
            }
        });
    }
}
