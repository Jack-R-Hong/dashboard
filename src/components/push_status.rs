use dioxus::prelude::*;

use crate::types::subscription::SubscriptionStatus;

#[component]
pub fn PushStatus() -> Element {
    let status = use_signal(|| SubscriptionStatus::NotSubscribed);

    let (icon, label, color) = match *status.read() {
        SubscriptionStatus::Active => ("\u{2705}", "Active", "text-green-600"),
        SubscriptionStatus::Expired => ("\u{26a0}\u{fe0f}", "Expired", "text-yellow-600"),
        SubscriptionStatus::NotSubscribed => ("\u{274c}", "Not subscribed", "text-red-600"),
    };

    rsx! {
        div { class: "flex items-center gap-1.5 text-sm {color}",
            span { "{icon}" }
            span { "{label}" }
        }
    }
}
