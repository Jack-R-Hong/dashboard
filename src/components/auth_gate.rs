use dioxus::prelude::*;

use crate::types::api::{PairRequest, PairResponse};

#[component]
pub fn AuthGate() -> Element {
    let mut otp_input = use_signal(|| String::new());
    let mut error_message = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);
    let mut paired = use_signal(|| false);

    let can_submit = otp_input.read().len() == 6 && !*loading.read();

    let on_submit = move |_| {
        let otp = otp_input.read().clone();
        if otp.len() != 6 {
            return;
        }

        loading.set(true);
        error_message.set(None);

        spawn(async move {
            match do_pair(otp).await {
                Ok(_resp) => {
                    paired.set(true);
                }
                Err(e) => {
                    error_message.set(Some(e));
                    otp_input.set(String::new());
                }
            }
            loading.set(false);
        });
    };

    if *paired.read() {
        return rsx! {
            crate::components::dashboard::Dashboard {}
        };
    }

    rsx! {
        div { class: "min-h-screen bg-gray-100 flex items-center justify-center p-4",
            div { class: "bg-white rounded-lg shadow-lg p-8 w-full max-w-md",
                h1 { class: "text-2xl font-bold text-center text-gray-800 mb-2",
                    "Pair ZeroClaw Dashboard"
                }
                p { class: "text-gray-600 text-center mb-6",
                    "Run "
                    code { class: "bg-gray-100 px-2 py-1 rounded text-sm",
                        "zeroclaw channel bind-webpush"
                    }
                    " in terminal and enter the 6-digit code"
                }

                div { class: "mb-4",
                    input {
                        r#type: "text",
                        placeholder: "000000",
                        maxlength: "6",
                        value: "{otp_input}",
                        class: "w-full text-center text-3xl tracking-widest font-mono border-2 border-gray-300 rounded-lg p-4 focus:border-blue-500 focus:outline-none",
                        oninput: move |e| {
                            let val: String = e.value().chars().filter(|c| c.is_ascii_digit()).take(6).collect();
                            otp_input.set(val);
                        },
                    }
                }

                if let Some(err) = error_message.read().as_ref() {
                    div { class: "bg-red-50 border border-red-200 text-red-700 rounded-lg p-3 mb-4 text-sm",
                        "{err}"
                    }
                }

                button {
                    class: if can_submit {
                        "w-full bg-blue-600 text-white font-semibold py-3 rounded-lg hover:bg-blue-700 transition-colors"
                    } else {
                        "w-full bg-gray-300 text-gray-500 font-semibold py-3 rounded-lg cursor-not-allowed"
                    },
                    disabled: !can_submit,
                    onclick: on_submit,
                    if *loading.read() {
                        "Pairing..."
                    } else {
                        "Pair"
                    }
                }
            }
        }
    }
}

async fn do_pair(otp: String) -> Result<PairResponse, String> {
    let _req = PairRequest {
        otp,
        browser_e2e_public_key: String::new(),
        device_name: "Browser".into(),
    };

    Err("Pairing not yet connected to server functions.".into())
}
