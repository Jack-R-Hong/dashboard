use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SendMessage {
    pub content: String,
    pub category: NotificationCategory,
    pub source: TriggerSource,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationCategory {
    Financial,
    Credential,
    AiResponse,
    Personal,
}

impl NotificationCategory {
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Financial => "\u{20bf}",
            Self::Credential => "\u{1f511}",
            Self::AiResponse => "\u{1f916}",
            Self::Personal => "\u{1f464}",
        }
    }

    pub fn color_class(&self) -> &'static str {
        match self {
            Self::Financial => "border-yellow-400 bg-yellow-50",
            Self::Credential => "border-red-400 bg-red-50",
            Self::AiResponse => "border-blue-400 bg-blue-50",
            Self::Personal => "border-gray-400 bg-gray-50",
        }
    }

    pub fn badge_class(&self) -> &'static str {
        match self {
            Self::Financial => "bg-yellow-400 text-yellow-900",
            Self::Credential => "bg-red-400 text-red-900",
            Self::AiResponse => "bg-blue-400 text-blue-900",
            Self::Personal => "bg-gray-400 text-gray-900",
        }
    }

    pub fn default_title(&self) -> &'static str {
        match self {
            Self::Financial => "Financial Alert",
            Self::Credential => "Credential Notification",
            Self::AiResponse => "AI Agent Response",
            Self::Personal => "Personal Message",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TriggerSource {
    AiAgent { agent_name: String },
    Scheduled { task_name: String },
    Manual { user: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecryptedNotification {
    pub id: String,
    pub content: String,
    pub category: NotificationCategory,
    pub source: TriggerSource,
    pub received_at: chrono::DateTime<chrono::Utc>,
    pub metadata: Option<serde_json::Value>,
}
