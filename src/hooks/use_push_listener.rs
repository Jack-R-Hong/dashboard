use dioxus::prelude::*;

pub fn use_push_listener() -> Signal<Option<Vec<u8>>> {
    use_signal(|| None::<Vec<u8>>)
}
