use egui::Ui;
use egui_plot::{Bar, BarChart as EguiBarChart, Legend, Plot};

use super::types::{ChartConfig, Series};

pub struct BarChart {
    config: ChartConfig,
    series: Vec<Series>,
    bar_width: f64,
}

impl BarChart {
    pub fn new(config: ChartConfig) -> Self {
        Self {
            config,
            series: Vec::new(),
            bar_width: 0.7,
        }
    }

    pub fn series(mut self, series: Series) -> Self {
        self.series.push(series);
        self
    }

    pub fn bar_width(mut self, width: f64) -> Self {
        self.bar_width = width;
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

        let group_count = self.series.len() as f64;

        plot.show(ui, |plot_ui| {
            for (idx, s) in self.series.iter().enumerate() {
                let offset = if group_count > 1.0 {
                    (idx as f64 - (group_count - 1.0) / 2.0) * self.bar_width
                } else {
                    0.0
                };

                let bars: Vec<Bar> = s
                    .points
                    .iter()
                    .map(|p| Bar::new(p.x + offset, p.y).width(self.bar_width))
                    .collect();

                let chart = EguiBarChart::new(&s.label, bars).color(s.color);

                plot_ui.bar_chart(chart);
            }
        });
    }
}
