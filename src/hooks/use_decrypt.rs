use dioxus::prelude::*;

use crate::types::notification::DecryptedNotification;

pub fn use_notifications() -> Signal<Vec<DecryptedNotification>> {
    use_signal(Vec::new)
}
