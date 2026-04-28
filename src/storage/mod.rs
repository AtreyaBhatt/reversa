use crate::log::LogEntry;
use rusqlite::Connection;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::task;

pub struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStorage {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                service TEXT NOT NULL,
                method TEXT NOT NULL,
                path TEXT NOT NULL,
                status INTEGER NOT NULL,
                latency_ms INTEGER NOT NULL,
                upstream TEXT NOT NULL,
                client_ip TEXT NOT NULL,
                request_id TEXT NOT NULL
            )",
            [],
        )?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_logs_service ON logs(service)", [])?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_logs_timestamp ON logs(timestamp)", [])?;
        
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }
    
    pub async fn insert_log(&self, entry: &LogEntry) -> anyhow::Result<i64> {
        let conn = self.conn.clone();
        let entry = entry.clone();
        
        let result = task::spawn_blocking(move || {
            let conn = conn.lock().unwrap();
            let timestamp = entry.timestamp.to_rfc3339();
            conn.execute(
                "INSERT INTO logs (timestamp, service, method, path, status, latency_ms, upstream, client_ip, request_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![
                    timestamp, entry.service, entry.method, entry.path, entry.status,
                    entry.latency_ms, entry.upstream, entry.client_ip, entry.request_id,
                ],
            )?;
            Ok::<i64, anyhow::Error>(conn.last_insert_rowid())
        }).await;
        
        match result {
            Ok(Ok(id)) => Ok(id),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(anyhow::anyhow!("{}", e)),
        }
    }
    
    pub async fn get_logs(&self, limit: usize, offset: usize) -> anyhow::Result<Vec<LogEntry>> {
        let conn = self.conn.clone();
        
        let result = task::spawn_blocking(move || {
            let conn = conn.lock().unwrap();
            let query = "SELECT id, timestamp, service, method, path, status, latency_ms, upstream, client_ip, request_id 
                     FROM logs ORDER BY timestamp DESC LIMIT ?1 OFFSET ?2";
            
            let mut stmt = conn.prepare(query)?;
            let rows = stmt.query_map(rusqlite::params![limit as i64, offset as i64], |row| {
                Ok(LogEntry {
                    id: Some(row.get(0)?),
                    timestamp: chrono::DateTime::parse_from_rfc3339(&row.get::<_, String>(1)?)
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                        .unwrap_or_else(|_| chrono::Utc::now()),
                    service: row.get(2)?,
                    method: row.get(3)?,
                    path: row.get(4)?,
                    status: row.get(5)?,
                    latency_ms: row.get(6)?,
                    upstream: row.get(7)?,
                    client_ip: row.get(8)?,
                    request_id: row.get(9)?,
                })
            })?;
            
            let mut logs = Vec::new();
            for row in rows {
                logs.push(row?);
            }
            Ok::<Vec<LogEntry>, anyhow::Error>(logs)
        }).await;
        
        match result {
            Ok(Ok(logs)) => Ok(logs),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(anyhow::anyhow!("{}", e)),
        }
    }
    
    pub async fn count_logs(&self) -> anyhow::Result<usize> {
        let conn = self.conn.clone();
        
        let result = task::spawn_blocking(move || {
            let conn = conn.lock().unwrap();
            let count: i64 = conn.query_row("SELECT COUNT(*) FROM logs", [], |row| row.get(0))?;
            Ok::<usize, anyhow::Error>(count as usize)
        }).await;
        
        match result {
            Ok(Ok(count)) => Ok(count),
            Ok(Err(e)) => Err(e),
            Err(e) => Err(anyhow::anyhow!("{}", e)),
        }
    }
}