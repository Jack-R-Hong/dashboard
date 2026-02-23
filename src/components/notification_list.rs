use dioxus::prelude::*;

use crate::types::notification::DecryptedNotification;

#[component]
pub fn NotificationList() -> Element {
    let notifications = use_signal(Vec::<DecryptedNotification>::new);

    if notifications.read().is_empty() {
        return rsx! {
            div { class: "text-center py-16",
                div { class: "text-gray-400 text-5xl mb-4", "📭" }
                p { class: "text-gray-500 text-lg",
                    "No notifications yet."
                }
                p { class: "text-gray-400 text-sm mt-2",
                    "Send a test from Settings to verify your setup."
                }
            }
        };
    }

    rsx! {
        div { class: "space-y-3",
            for notif in notifications.read().iter().rev() {
                crate::components::notification_card::NotificationCard {
                    key: "{notif.id}",
                    notification: notif.clone(),
                }
            }
        }
    }
}
