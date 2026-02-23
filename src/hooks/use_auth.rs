use dioxus::prelude::*;

#[derive(Clone, Debug)]
pub struct AuthState {
    pub jwt: Signal<Option<String>>,
    pub refresh_token: Signal<Option<String>>,
    pub server_public_key: Signal<Option<Vec<u8>>>,
    pub pairing_id: Signal<Option<String>>,
}

impl AuthState {
    pub fn is_authenticated(&self) -> bool {
        self.jwt.read().is_some()
    }

    pub fn clear(&mut self) {
        self.jwt.set(None);
        self.refresh_token.set(None);
        self.server_public_key.set(None);
        self.pairing_id.set(None);
    }
}

pub fn use_auth() -> AuthState {
    let jwt = use_signal(|| None::<String>);
    let refresh_token = use_signal(|| None::<String>);
    let server_public_key = use_signal(|| None::<Vec<u8>>);
    let pairing_id = use_signal(|| None::<String>);

    AuthState {
        jwt,
        refresh_token,
        server_public_key,
        pairing_id,
    }
}
