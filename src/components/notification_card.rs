use dioxus::prelude::*;

use crate::types::notification::{DecryptedNotification, NotificationCategory};

#[component]
pub fn NotificationCard(notification: DecryptedNotification) -> Element {
    let mut revealed = use_signal(|| false);
    let category = notification.category;
    let is_credential = category == NotificationCategory::Credential;

    let border_color = match category {
        NotificationCategory::Financial => "border-l-yellow-400",
        NotificationCategory::Credential => "border-l-red-400",
        NotificationCategory::AiResponse => "border-l-blue-400",
        NotificationCategory::Personal => "border-l-gray-400",
    };

    let time_ago = format_time_ago(&notification.received_at);

    rsx! {
        div {
            class: "bg-white rounded-lg shadow-sm border border-gray-200 border-l-4 {border_color} p-4 hover:bg-gray-50 transition-colors",

            div { class: "flex items-start gap-3",
                span {
                    class: "inline-flex items-center justify-center w-8 h-8 rounded-full text-sm {category.badge_class()}",
                    "{category.icon()}"
                }

                div { class: "flex-1 min-w-0",
                    div { class: "flex items-center justify-between mb-1",
                        h3 { class: "font-semibold text-gray-800 text-sm",
                            "{category.default_title()}"
                        }
                        span { class: "text-xs text-gray-400",
                            "{time_ago}"
                        }
                    }

                    if is_credential && !*revealed.read() {
                        button {
                            class: "text-sm text-blue-600 hover:text-blue-800 font-medium",
                            onclick: move |_| {
                                revealed.set(true);
                            },
                            "Click to reveal"
                        }
                    } else if is_credential && *revealed.read() {
                        div {
                            p { class: "text-sm text-gray-700 font-mono bg-gray-100 p-2 rounded",
                                "{notification.content}"
                            }
                            button {
                                class: "text-xs text-gray-500 hover:text-gray-700 mt-1",
                                onclick: move |_| revealed.set(false),
                                "Hide"
                            }
                        }
                    } else {
                        p { class: "text-sm text-gray-700",
                            "{notification.content}"
                        }
                    }
                }
            }
        }
    }
}

fn format_time_ago(time: &chrono::DateTime<chrono::Utc>) -> String {
    let now = chrono::Utc::now();
    let duration = now.signed_duration_since(time);

    if duration.num_seconds() < 60 {
        "just now".into()
    } else if duration.num_minutes() < 60 {
        format!("{}m ago", duration.num_minutes())
    } else if duration.num_hours() < 24 {
        format!("{}h ago", duration.num_hours())
    } else {
        format!("{}d ago", duration.num_days())
    }
}
