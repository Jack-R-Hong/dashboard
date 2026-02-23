use rand::Rng;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const OTP_EXPIRY: Duration = Duration::from_secs(300);
const OTP_LENGTH: usize = 6;

pub struct OtpStore {
    inner: Mutex<Option<OtpEntry>>,
}

struct OtpEntry {
    code: String,
    created_at: Instant,
    used: bool,
}

impl OtpStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(None),
        }
    }

    pub fn generate(&self) -> String {
        let mut rng = rand::thread_rng();
        let code: String = (0..OTP_LENGTH)
            .map(|_| rng.gen_range(0..10).to_string())
            .collect();

        let mut store = self.inner.lock().unwrap();
        *store = Some(OtpEntry {
            code: code.clone(),
            created_at: Instant::now(),
            used: false,
        });

        code
    }

    pub fn validate(&self, input: &str) -> OtpValidationResult {
        let mut store = self.inner.lock().unwrap();

        let entry = match store.as_mut() {
            Some(e) => e,
            None => return OtpValidationResult::Invalid,
        };

        if entry.used {
            return OtpValidationResult::Invalid;
        }

        if entry.created_at.elapsed() > OTP_EXPIRY {
            *store = None;
            return OtpValidationResult::Expired;
        }

        if input.len() != OTP_LENGTH || !input.chars().all(|c| c.is_ascii_digit()) {
            return OtpValidationResult::Invalid;
        }

        use subtle::ConstantTimeEq;
        let is_valid = input.as_bytes().ct_eq(entry.code.as_bytes()).into();

        if is_valid {
            entry.used = true;
            OtpValidationResult::Valid
        } else {
            OtpValidationResult::Invalid
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum OtpValidationResult {
    Valid,
    Invalid,
    Expired,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn otp_generates_6_digit_numeric() {
        let store = OtpStore::new();
        let code = store.generate();
        assert_eq!(code.len(), 6);
        assert!(code.chars().all(|c| c.is_ascii_digit()));
    }

    #[test]
    fn valid_otp_accepted() {
        let store = OtpStore::new();
        let code = store.generate();
        assert_eq!(store.validate(&code), OtpValidationResult::Valid);
    }

    #[test]
    fn invalid_otp_rejected() {
        let store = OtpStore::new();
        let _code = store.generate();
        assert_eq!(store.validate("000000"), OtpValidationResult::Invalid);
    }

    #[test]
    fn otp_cannot_be_reused() {
        let store = OtpStore::new();
        let code = store.generate();
        assert_eq!(store.validate(&code), OtpValidationResult::Valid);
        assert_eq!(store.validate(&code), OtpValidationResult::Invalid);
    }

    #[test]
    fn wrong_format_rejected() {
        let store = OtpStore::new();
        let _code = store.generate();
        assert_eq!(store.validate("abc"), OtpValidationResult::Invalid);
        assert_eq!(store.validate("12345"), OtpValidationResult::Invalid);
        assert_eq!(store.validate("1234567"), OtpValidationResult::Invalid);
    }

    #[test]
    fn no_otp_returns_invalid() {
        let store = OtpStore::new();
        assert_eq!(store.validate("123456"), OtpValidationResult::Invalid);
    }
}
