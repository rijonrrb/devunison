#![forbid(unsafe_code)]
use devunison_core::{Event, Theme};
use rusqlite::{params, Connection};
use std::path::Path;

pub const SCHEMA_VERSION: u32 = 2;
#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("Local database operation failed")]
    Sql(#[from] rusqlite::Error),
    #[error("Database schema is newer than this application")]
    NewerSchema,
    #[error("Invalid stored setting")]
    InvalidSetting,
}
pub struct Store {
    conn: Connection,
}
impl Store {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        Self::initialize(Connection::open(path)?)
    }
    fn initialize(mut conn: Connection) -> Result<Self, StorageError> {
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;
        let version: u32 = conn.pragma_query_value(None, "user_version", |r| r.get(0))?;
        if version > SCHEMA_VERSION {
            return Err(StorageError::NewerSchema);
        }
        let tx = conn.transaction()?;
        if version < 1 {
            tx.execute_batch("CREATE TABLE settings (key TEXT PRIMARY KEY NOT NULL, value TEXT NOT NULL); INSERT INTO settings VALUES ('theme','system');")?;
        }
        if version < 2 {
            tx.execute_batch("CREATE TABLE events (id INTEGER PRIMARY KEY AUTOINCREMENT, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, kind TEXT NOT NULL, message TEXT NOT NULL);")?;
        }
        tx.pragma_update(None, "user_version", SCHEMA_VERSION)?;
        tx.commit()?;
        Ok(Self { conn })
    }
    pub fn schema_version(&self) -> Result<u32, StorageError> {
        Ok(self
            .conn
            .pragma_query_value(None, "user_version", |r| r.get(0))?)
    }
    pub fn theme(&self) -> Result<Theme, StorageError> {
        let value: String =
            self.conn
                .query_row("SELECT value FROM settings WHERE key='theme'", [], |r| {
                    r.get(0)
                })?;
        Theme::parse(&value).map_err(|_| StorageError::InvalidSetting)
    }
    pub fn set_theme(&mut self, theme: Theme) -> Result<(), StorageError> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE settings SET value=?1 WHERE key='theme'",
            [theme.as_str()],
        )?;
        tx.execute(
            "INSERT INTO events(kind,message) VALUES ('settings','Appearance preference updated')",
            [],
        )?;
        tx.execute(
            "DELETE FROM events WHERE id NOT IN (SELECT id FROM events ORDER BY id DESC LIMIT 200)",
            [],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn record_start(&self) -> Result<(), StorageError> {
        self.conn.execute(
            "INSERT INTO events(kind,message) VALUES (?1,?2)",
            params!["system", "Application initialized"],
        )?;
        self.conn.execute(
            "DELETE FROM events WHERE id NOT IN (SELECT id FROM events ORDER BY id DESC LIMIT 200)",
            [],
        )?;
        Ok(())
    }
    pub fn recent_events(&self) -> Result<Vec<Event>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,created_at,kind,message FROM events ORDER BY id DESC LIMIT 50")?;
        let rows = stmt.query_map([], |r| {
            Ok(Event {
                id: r.get(0)?,
                created_at: r.get(1)?,
                kind: r.get(2)?,
                message: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn memory() -> Store {
        Store::initialize(Connection::open_in_memory().unwrap()).unwrap()
    }
    #[test]
    fn fresh_migration() {
        let s = memory();
        assert_eq!(s.schema_version().unwrap(), 2);
        assert_eq!(s.theme().unwrap(), Theme::System);
    }
    #[test]
    fn upgrade_preserves_theme() {
        let c = Connection::open_in_memory().unwrap();
        c.execute_batch("CREATE TABLE settings(key TEXT PRIMARY KEY NOT NULL,value TEXT NOT NULL);INSERT INTO settings VALUES ('theme','dark'); PRAGMA user_version=1;").unwrap();
        let s = Store::initialize(c).unwrap();
        assert_eq!(s.theme().unwrap(), Theme::Dark);
        assert_eq!(s.schema_version().unwrap(), 2);
    }
    #[test]
    fn refuses_future_schema() {
        let c = Connection::open_in_memory().unwrap();
        c.pragma_update(None, "user_version", 99).unwrap();
        assert!(matches!(
            Store::initialize(c),
            Err(StorageError::NewerSchema)
        ));
    }
    #[test]
    fn writes_setting_and_event() {
        let mut s = memory();
        s.set_theme(Theme::Light).unwrap();
        assert_eq!(s.theme().unwrap(), Theme::Light);
        assert_eq!(s.recent_events().unwrap().len(), 1);
    }
    #[test]
    fn bounded_events() {
        let s = memory();
        for _ in 0..215 {
            s.record_start().unwrap();
        }
        let count: i64 = s
            .conn
            .query_row("SELECT count(*) FROM events", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 200);
        assert_eq!(s.recent_events().unwrap().len(), 50);
    }
    #[test]
    fn rejects_corrupt_preference() {
        let s = memory();
        s.conn
            .execute("UPDATE settings SET value='invalid' WHERE key='theme'", [])
            .unwrap();
        assert!(matches!(s.theme(), Err(StorageError::InvalidSetting)));
    }
    #[test]
    fn rollback_on_event_failure() {
        let mut s = memory();
        s.conn.execute_batch("DROP TABLE events").unwrap();
        assert!(s.set_theme(Theme::Dark).is_err());
        assert_eq!(s.theme().unwrap(), Theme::System);
    }
    #[test]
    fn file_reopen_preserves_settings_and_events() {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "devunison-storage-test-{}-{nonce}",
            std::process::id()
        ));
        std::fs::create_dir(&root).unwrap();
        let path = root.join("local.sqlite3");
        {
            let mut store = Store::open(&path).unwrap();
            store.set_theme(Theme::Dark).unwrap();
        }
        {
            let store = Store::open(&path).unwrap();
            assert_eq!(store.theme().unwrap(), Theme::Dark);
            assert_eq!(store.schema_version().unwrap(), SCHEMA_VERSION);
            assert_eq!(store.recent_events().unwrap().len(), 1);
        }
        std::fs::remove_dir_all(&root).unwrap();
    }
}
