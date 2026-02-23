use dioxus::prelude::*;

#[component]
pub fn SecurityPanel() -> Element {
    let mut rotating = use_signal(|| false);
    let mut result_message = use_signal(|| None::<(bool, String)>);
    let mut show_confirm = use_signal(|| false);

    let on_rotate = move |_| {
        show_confirm.set(true);
    };

    let on_confirm = move |_| {
        show_confirm.set(false);
        rotating.set(true);
        result_message.set(None);

        spawn(async move {
            rotating.set(false);
            result_message.set(Some((false, "Key rotation not yet connected to server.".into())));
        });
    };

    rsx! {
        div { class: "bg-white rounded-lg shadow-sm border border-gray-200 p-6",
            h3 { class: "text-lg font-semibold text-gray-800 mb-4",
                "Security"
            }

            div { class: "space-y-3 mb-4",
                div { class: "flex justify-between text-sm",
                    span { class: "text-gray-500", "Key Status" }
                    span { class: "text-green-600 font-medium", "Active" }
                }
            }

            if *show_confirm.read() {
                div { class: "bg-yellow-50 border border-yellow-200 rounded-lg p-4 mb-4",
                    p { class: "text-sm text-yellow-800 mb-3",
                        "This will generate new encryption keys. Old notifications will not be decryptable. Continue?"
                    }
                    div { class: "flex gap-2",
                        button {
                            class: "px-4 py-2 bg-yellow-600 text-white text-sm rounded-lg hover:bg-yellow-700",
                            onclick: on_confirm,
                            "Confirm"
                        }
                        button {
                            class: "px-4 py-2 bg-gray-200 text-gray-700 text-sm rounded-lg hover:bg-gray-300",
                            onclick: move |_| show_confirm.set(false),
                            "Cancel"
                        }
                    }
                }
            }

            if let Some((success, msg)) = result_message.read().as_ref() {
                div {
                    class: if *success { "bg-green-50 border border-green-200 text-green-700 rounded-lg p-3 mb-4 text-sm" } else { "bg-red-50 border border-red-200 text-red-700 rounded-lg p-3 mb-4 text-sm" },
                    "{msg}"
                }
            }

            button {
                class: "w-full px-4 py-2 bg-orange-600 text-white text-sm rounded-lg hover:bg-orange-700 transition-colors disabled:bg-gray-300 disabled:cursor-not-allowed",
                disabled: *rotating.read() || *show_confirm.read(),
                onclick: on_rotate,
                if *rotating.read() {
                    "Rotating..."
                } else {
                    "Rotate Encryption Keys"
                }
            }
        }
    }
}
