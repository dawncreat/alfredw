use rusqlite::Connection;
use std::path::Path;

pub fn open(data_dir: &Path) -> anyhow::Result<Connection> {
    std::fs::create_dir_all(data_dir)?;
    let conn = Connection::open(data_dir.join("alfredw.db"))?;
    init(&conn)?;
    Ok(conn)
}

fn init(conn: &Connection) -> anyhow::Result<()> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS usage (
            item_id   TEXT PRIMARY KEY,
            count     INTEGER NOT NULL DEFAULT 0,
            last_used INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS executions (
            id       INTEGER PRIMARY KEY AUTOINCREMENT,
            ts       INTEGER NOT NULL,
            item_id  TEXT NOT NULL,
            category TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS clips (
            id      INTEGER PRIMARY KEY AUTOINCREMENT,
            kind    TEXT NOT NULL,            -- 'text' | 'image' | 'file'
            text    TEXT,
            image   BLOB,                     -- raw RGBA
            width   INTEGER,
            height  INTEGER,
            created INTEGER NOT NULL,
            pinned  INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS snippets (
            id          TEXT PRIMARY KEY,
            collection  TEXT NOT NULL DEFAULT 'Default',
            name        TEXT NOT NULL,
            keyword     TEXT NOT NULL,
            content     TEXT NOT NULL,
            auto_expand INTEGER NOT NULL DEFAULT 0
        );
        CREATE INDEX IF NOT EXISTS idx_clips_created ON clips(created DESC);
        CREATE INDEX IF NOT EXISTS idx_exec_ts ON executions(ts);
        "#,
    )?;
    Ok(())
}
