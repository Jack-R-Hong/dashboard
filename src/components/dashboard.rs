use dioxus::prelude::*;

#[component]
pub fn Dashboard() -> Element {
    let mut show_settings = use_signal(|| false);

    if *show_settings.read() {
        return rsx! {
            crate::components::settings::Settings {
                on_back: move |_| show_settings.set(false),
            }
        };
    }

    rsx! {
        div { class: "min-h-screen bg-gray-50",
            header { class: "sticky top-0 z-10 bg-white border-b border-gray-200 px-4 py-3 sm:px-6",
                div { class: "flex items-center justify-between max-w-4xl mx-auto",
                    h1 { class: "text-xl font-bold text-gray-800",
                        "ZeroClaw Dashboard"
                    }
                    div { class: "flex items-center gap-4",
                        crate::components::push_status::PushStatus {}
                        button {
                            class: "text-gray-500 hover:text-gray-700 p-2 rounded-lg hover:bg-gray-100 transition-colors",
                            onclick: move |_| show_settings.set(true),
                            "Settings"
                        }
                    }
                }
            }

            main { class: "max-w-4xl mx-auto p-4 sm:p-6",
                crate::components::notification_list::NotificationList {}
            }
        }
    }
}
