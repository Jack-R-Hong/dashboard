use egui::Color32;

#[derive(Clone, Debug)]
pub struct DataPoint {
    pub x: f64,
    pub y: f64,
}

impl DataPoint {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

impl From<(f64, f64)> for DataPoint {
    fn from((x, y): (f64, f64)) -> Self {
        Self { x, y }
    }
}

impl From<[f64; 2]> for DataPoint {
    fn from([x, y]: [f64; 2]) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Debug)]
pub struct Series {
    pub label: String,
    pub points: Vec<DataPoint>,
    pub color: Color32,
    pub width: f32,
}

impl Series {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            points: Vec::new(),
            color: Color32::LIGHT_BLUE,
            width: 2.0,
        }
    }

    pub fn points(mut self, points: impl IntoIterator<Item = impl Into<DataPoint>>) -> Self {
        self.points = points.into_iter().map(Into::into).collect();
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }
}

#[derive(Clone, Debug)]
pub struct ChartConfig {
    pub title: String,
    pub x_label: String,
    pub y_label: String,
    pub width: f32,
    pub height: f32,
    pub show_legend: bool,
    pub show_grid: bool,
    pub allow_zoom: bool,
    pub allow_drag: bool,
}

impl Default for ChartConfig {
    fn default() -> Self {
        Self {
            title: String::new(),
            x_label: String::new(),
            y_label: String::new(),
            width: 400.0,
            height: 300.0,
            show_legend: true,
            show_grid: true,
            allow_zoom: true,
            allow_drag: true,
        }
    }
}

impl ChartConfig {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn x_label(mut self, label: impl Into<String>) -> Self {
        self.x_label = label.into();
        self
    }

    pub fn y_label(mut self, label: impl Into<String>) -> Self {
        self.y_label = label.into();
        self
    }

    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    pub fn legend(mut self, show: bool) -> Self {
        self.show_legend = show;
        self
    }

    pub fn interactive(mut self, zoom: bool, drag: bool) -> Self {
        self.allow_zoom = zoom;
        self.allow_drag = drag;
        self
    }
}
