use anyhow::{Context, Result};
use argon2::{password_hash::SaltString, Argon2};
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn open(master_password: &str) -> Result<Self> {
        let db_path = Self::db_path()?;
        Self::open_at(db_path, master_password)
    }

    pub fn open_at(path: PathBuf, master_password: &str) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create directory: {}", parent.display()))?;
        }

        let conn = Connection::open(&path)
            .with_context(|| format!("Failed to open database at {}", path.display()))?;

        let db_key = Self::derive_key(master_password)?;
        let hex_key = hex::encode(&db_key);
        conn.pragma_update(None, "key", &format!("x'{hex_key}'"))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;

        conn.execute_batch("SELECT count(*) FROM sqlite_master;")
            .context("Database key validation failed - incorrect master password")?;

        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.run_migrations()?;
        Ok(db)
    }

    fn db_path() -> Result<PathBuf> {
        let home = std::env::var("HOME").context("HOME environment variable not set")?;
        Ok(PathBuf::from(home).join(".zeroclaw").join("dashboard.db"))
    }

    fn derive_key(password: &str) -> Result<Vec<u8>> {
        let salt = b"zeroclaw-dashboard-salt-v1";
        let mut key = vec![0u8; 32];
        let argon2 = Argon2::default();
        argon2
            .hash_password_into(password.as_bytes(), salt, &mut key)
            .map_err(|e| anyhow::anyhow!("Key derivation failed: {e}"))?;
        Ok(key)
    }

    fn run_migrations(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS subscriptions (
                id          TEXT PRIMARY KEY,
                endpoint    TEXT NOT NULL,
                p256dh      BLOB NOT NULL,
                auth        BLOB NOT NULL,
                created_at  INTEGER NOT NULL,
                last_used   INTEGER,
                user_agent  TEXT,
                active      INTEGER DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS keys (
                key_id      TEXT PRIMARY KEY,
                key_type    TEXT NOT NULL,
                key_data    BLOB NOT NULL,
                created_at  INTEGER NOT NULL,
                expires_at  INTEGER,
                active      INTEGER DEFAULT 1
            );

            CREATE TABLE IF NOT EXISTS pairing (
                id          TEXT PRIMARY KEY,
                device_name TEXT NOT NULL,
                jwt_secret  BLOB NOT NULL,
                e2e_pubkey  BLOB NOT NULL,
                paired_at   INTEGER NOT NULL,
                last_seen   INTEGER
            );

            CREATE TABLE IF NOT EXISTS used_refresh_tokens (
                token_hash  TEXT PRIMARY KEY,
                expired_at  INTEGER NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    pub fn with_conn<F, T>(&self, f: F) -> Result<T>
    where
        F: FnOnce(&Connection) -> Result<T>,
    {
        let conn = self.conn.lock().unwrap();
        f(&conn)
    }

    pub fn store_pairing(
        &self,
        id: &str,
        device_name: &str,
        jwt_secret: &[u8],
        e2e_pubkey: &[u8],
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO pairing (id, device_name, jwt_secret, e2e_pubkey, paired_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                rusqlite::params![id, device_name, jwt_secret, e2e_pubkey, now],
            )?;
            Ok(())
        })
    }

    pub fn store_key(&self, key_id: &str, key_type: &str, key_data: &[u8]) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO keys (key_id, key_type, key_data, created_at, active) VALUES (?1, ?2, ?3, ?4, 1)",
                rusqlite::params![key_id, key_type, key_data, now],
            )?;
            Ok(())
        })
    }

    pub fn get_active_key(&self, key_type: &str) -> Result<Option<(String, Vec<u8>)>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT key_id, key_data FROM keys WHERE key_type = ?1 AND active = 1 ORDER BY created_at DESC LIMIT 1",
            )?;
            let result = stmt
                .query_row(rusqlite::params![key_type], |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Vec<u8>>(1)?))
                })
                .optional();
            match result {
                Ok(val) => Ok(val),
                Err(e) => Err(e.into()),
            }
        })
    }

    pub fn deactivate_keys(&self, key_type: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE keys SET active = 0 WHERE key_type = ?1 AND active = 1",
                rusqlite::params![key_type],
            )?;
            Ok(())
        })
    }

    pub fn get_pairing(&self) -> Result<Option<PairingRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, device_name, jwt_secret, e2e_pubkey, paired_at, last_seen FROM pairing ORDER BY paired_at DESC LIMIT 1",
            )?;
            let result = stmt
                .query_row([], |row| {
                    Ok(PairingRecord {
                        id: row.get(0)?,
                        device_name: row.get(1)?,
                        jwt_secret: row.get(2)?,
                        e2e_pubkey: row.get(3)?,
                        paired_at: row.get(4)?,
                        last_seen: row.get(5)?,
                    })
                })
                .optional();
            match result {
                Ok(val) => Ok(val),
                Err(e) => Err(e.into()),
            }
        })
    }

    pub fn store_subscription(
        &self,
        id: &str,
        endpoint: &str,
        p256dh: &[u8],
        auth: &[u8],
        user_agent: Option<&str>,
    ) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR REPLACE INTO subscriptions (id, endpoint, p256dh, auth, created_at, user_agent, active) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
                rusqlite::params![id, endpoint, p256dh, auth, now, user_agent],
            )?;
            Ok(())
        })
    }

    pub fn get_active_subscriptions(&self) -> Result<Vec<SubscriptionRecord>> {
        self.with_conn(|conn| {
            let mut stmt = conn.prepare(
                "SELECT id, endpoint, p256dh, auth, created_at, last_used, user_agent FROM subscriptions WHERE active = 1",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok(SubscriptionRecord {
                    id: row.get(0)?,
                    endpoint: row.get(1)?,
                    p256dh: row.get(2)?,
                    auth: row.get(3)?,
                    created_at: row.get(4)?,
                    last_used: row.get(5)?,
                    user_agent: row.get(6)?,
                })
            })?;
            let mut subs = Vec::new();
            for row in rows {
                subs.push(row?);
            }
            Ok(subs)
        })
    }

    pub fn deactivate_subscription(&self, id: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE subscriptions SET active = 0 WHERE id = ?1",
                rusqlite::params![id],
            )?;
            Ok(())
        })
    }

    pub fn deactivate_subscription_by_endpoint(&self, endpoint: &str) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE subscriptions SET active = 0 WHERE endpoint = ?1",
                rusqlite::params![endpoint],
            )?;
            Ok(())
        })
    }

    pub fn update_subscription_last_used(&self, id: &str) -> Result<()> {
        let now = chrono::Utc::now().timestamp();
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE subscriptions SET last_used = ?1 WHERE id = ?2",
                rusqlite::params![now, id],
            )?;
            Ok(())
        })
    }

    pub fn is_refresh_token_used(&self, token_hash: &str) -> Result<bool> {
        self.with_conn(|conn| {
            let count: i64 = conn.query_row(
                "SELECT COUNT(*) FROM used_refresh_tokens WHERE token_hash = ?1",
                rusqlite::params![token_hash],
                |row| row.get(0),
            )?;
            Ok(count > 0)
        })
    }

    pub fn mark_refresh_token_used(&self, token_hash: &str) -> Result<()> {
        let expires = chrono::Utc::now().timestamp() + 7 * 24 * 3600;
        self.with_conn(|conn| {
            conn.execute(
                "INSERT OR IGNORE INTO used_refresh_tokens (token_hash, expired_at) VALUES (?1, ?2)",
                rusqlite::params![token_hash, expires],
            )?;
            Ok(())
        })
    }

    pub fn update_pairing_e2e_pubkey(&self, new_pubkey: &[u8]) -> Result<()> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE pairing SET e2e_pubkey = ?1 WHERE id = (SELECT id FROM pairing ORDER BY paired_at DESC LIMIT 1)",
                rusqlite::params![new_pubkey],
            )?;
            Ok(())
        })
    }
}

use rusqlite::OptionalExtension;

#[derive(Debug)]
pub struct PairingRecord {
    pub id: String,
    pub device_name: String,
    pub jwt_secret: Vec<u8>,
    pub e2e_pubkey: Vec<u8>,
    pub paired_at: i64,
    pub last_seen: Option<i64>,
}

#[derive(Debug)]
pub struct SubscriptionRecord {
    pub id: String,
    pub endpoint: String,
    pub p256dh: Vec<u8>,
    pub auth: Vec<u8>,
    pub created_at: i64,
    pub last_used: Option<i64>,
    pub user_agent: Option<String>,
}
