use dioxus::prelude::*;

#[component]
pub fn Settings(on_back: EventHandler<()>) -> Element {
    let mut test_loading = use_signal(|| false);
    let mut test_result = use_signal(|| None::<(bool, String)>);

    let on_test = move |_| {
        test_loading.set(true);
        test_result.set(None);

        spawn(async move {
            test_loading.set(false);
            test_result.set(Some((false, "Test notification not yet connected.".into())));
        });
    };

    rsx! {
        div { class: "min-h-screen bg-gray-50",
            header { class: "sticky top-0 z-10 bg-white border-b border-gray-200 px-4 py-3 sm:px-6",
                div { class: "flex items-center gap-4 max-w-4xl mx-auto",
                    button {
                        class: "text-gray-500 hover:text-gray-700 p-2 rounded-lg hover:bg-gray-100",
                        onclick: move |_| on_back.call(()),
                        "< Back"
                    }
                    h1 { class: "text-xl font-bold text-gray-800",
                        "Settings"
                    }
                }
            }

            main { class: "max-w-4xl mx-auto p-4 sm:p-6 space-y-6",
                div { class: "bg-white rounded-lg shadow-sm border border-gray-200 p-6",
                    h3 { class: "text-lg font-semibold text-gray-800 mb-4",
                        "Subscription"
                    }
                    crate::components::push_status::PushStatus {}
                }

                crate::components::security_panel::SecurityPanel {}

                div { class: "bg-white rounded-lg shadow-sm border border-gray-200 p-6",
                    h3 { class: "text-lg font-semibold text-gray-800 mb-4",
                        "Test Notification"
                    }
                    p { class: "text-sm text-gray-500 mb-4",
                        "Send a test notification to verify push subscription."
                    }

                    if let Some((success, msg)) = test_result.read().as_ref() {
                        div {
                            class: if *success { "bg-green-50 border border-green-200 text-green-700 rounded-lg p-3 mb-4 text-sm" } else { "bg-red-50 border border-red-200 text-red-700 rounded-lg p-3 mb-4 text-sm" },
                            "{msg}"
                        }
                    }

                    button {
                        class: "px-6 py-2 bg-blue-600 text-white text-sm rounded-lg hover:bg-blue-700 transition-colors disabled:bg-gray-300 disabled:cursor-not-allowed",
                        disabled: *test_loading.read(),
                        onclick: on_test,
                        if *test_loading.read() {
                            "Sending..."
                        } else {
                            "Send Test"
                        }
                    }
                }
            }
        }
    }
}
