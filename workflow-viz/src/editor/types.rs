use egui::Color32;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PortType {
    Trigger,
    String,
    Number,
    Json,
    Any,
}

impl PortType {
    pub fn color(&self) -> Color32 {
        match self {
            Self::Trigger => Color32::from_rgb(200, 200, 200),
            Self::String => Color32::from_rgb(100, 200, 100),
            Self::Number => Color32::from_rgb(100, 150, 250),
            Self::Json => Color32::from_rgb(220, 180, 60),
            Self::Any => Color32::from_rgb(180, 180, 180),
        }
    }

    pub fn compatible_with(&self, other: &Self) -> bool {
        matches!((self, other), (Self::Any, _) | (_, Self::Any)) || self == other
    }
}

#[derive(Clone, Debug)]
pub struct PortDef {
    pub name: String,
    pub port_type: PortType,
}

impl PortDef {
    pub fn new(name: impl Into<String>, port_type: PortType) -> Self {
        Self {
            name: name.into(),
            port_type,
        }
    }

    pub fn trigger(name: impl Into<String>) -> Self {
        Self::new(name, PortType::Trigger)
    }

    pub fn string(name: impl Into<String>) -> Self {
        Self::new(name, PortType::String)
    }

    pub fn number(name: impl Into<String>) -> Self {
        Self::new(name, PortType::Number)
    }

    pub fn json(name: impl Into<String>) -> Self {
        Self::new(name, PortType::Json)
    }
}
