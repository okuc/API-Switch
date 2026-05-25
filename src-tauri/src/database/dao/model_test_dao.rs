use crate::database::{lock_conn, Database};
use crate::error::AppError;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTestRecord {
    pub id: i64,
    pub entry_id: String,
    pub channel_id: String,
    pub model: String,
    pub group_name: String,
    pub success: bool,
    pub latency_ms: i64,
    pub error_message: String,
    pub test_date: String,
    pub created_at: i64,
}

impl Database {
    pub fn insert_test_record(&self, record: &ModelTestRecord) -> Result<i64, AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO model_test_records
             (entry_id, channel_id, model, group_name, success, latency_ms, error_message, test_date, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![
                record.entry_id,
                record.channel_id,
                record.model,
                record.group_name,
                record.success as i64,
                record.latency_ms,
                record.error_message,
                record.test_date,
                record.created_at,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_records_by_entry(
        &self,
        entry_id: &str,
        limit: i64,
    ) -> Result<Vec<ModelTestRecord>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn.prepare(
            "SELECT id, entry_id, channel_id, model, group_name, success, latency_ms,
                    error_message, test_date, created_at
             FROM model_test_records
             WHERE entry_id = ?1
             ORDER BY created_at DESC
             LIMIT ?2",
        )?;
        let records = stmt
            .query_map(rusqlite::params![entry_id, limit], row_to_record)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(records)
    }

    pub fn get_records_by_date(&self, date: &str) -> Result<Vec<ModelTestRecord>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn.prepare(
            "SELECT id, entry_id, channel_id, model, group_name, success, latency_ms,
                    error_message, test_date, created_at
             FROM model_test_records
             WHERE test_date = ?1
             ORDER BY created_at DESC",
        )?;
        let records = stmt
            .query_map(rusqlite::params![date], row_to_record)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(records)
    }

    pub fn delete_records_by_entry(&self, entry_id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM model_test_records WHERE entry_id = ?1",
            rusqlite::params![entry_id],
        )?;
        Ok(())
    }

    /// Delete test records older than the specified number of days.
    /// Returns count of deleted records.
    pub fn delete_old_test_records(&self, days: i64) -> Result<i64, AppError> {
        let conn = lock_conn!(self.conn);
        let threshold = chrono::Utc::now().date_naive() - chrono::Duration::days(days);
        let cutoff = threshold.format("%Y-%m-%d").to_string();
        let deleted = conn.execute(
            "DELETE FROM model_test_records WHERE test_date < ?1",
            rusqlite::params![cutoff],
        )?;
        Ok(deleted as i64)
    }

    pub fn get_consecutive_failure_count(
        &self,
        entry_id: &str,
        date: &str,
    ) -> Result<i32, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn.prepare(
            "SELECT DISTINCT test_date, success
             FROM model_test_records
             WHERE entry_id = ?1 AND test_date <= ?2
             ORDER BY test_date DESC",
        )?;
        let rows: Vec<(String, i64)> = stmt
            .query_map(rusqlite::params![entry_id, date], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;

        let mut count: i32 = 0;
        for (_, success) in &rows {
            if *success == 0 {
                count += 1;
            } else {
                break;
            }
        }
        Ok(count)
    }
}

fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<ModelTestRecord> {
    let success_i: i64 = row.get(5)?;
    Ok(ModelTestRecord {
        id: row.get(0)?,
        entry_id: row.get(1)?,
        channel_id: row.get(2)?,
        model: row.get(3)?,
        group_name: row.get(4)?,
        success: success_i != 0,
        latency_ms: row.get(6)?,
        error_message: row.get(7)?,
        test_date: row.get(8)?,
        created_at: row.get(9)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::Database;

    fn setup_test_db() -> Database {
        let db = Database::open_in_memory().expect("Failed to create in-memory database");
        db.create_tables().expect("Failed to create tables");
        db
    }

    fn make_record(entry_id: &str, success: bool, date: &str, created_at: i64) -> ModelTestRecord {
        ModelTestRecord {
            id: 0,
            entry_id: entry_id.to_string(),
            channel_id: "ch_test".to_string(),
            model: "gpt-4o".to_string(),
            group_name: "auto".to_string(),
            success,
            latency_ms: if success { 500 } else { 0 },
            error_message: if success { String::new() } else { "timeout".to_string() },
            test_date: date.to_string(),
            created_at,
        }
    }

    #[test]
    fn test_insert_and_query_by_entry() {
        let db = setup_test_db();
        let r = make_record("entry_1", true, "2026-05-01", 1000);
        let id = db.insert_test_record(&r).unwrap();
        assert!(id > 0);
        let records = db.get_records_by_entry("entry_1", 10).unwrap();
        assert_eq!(records.len(), 1);
        assert!(records[0].success);
    }

    #[test]
    fn test_get_records_by_date() {
        let db = setup_test_db();
        db.insert_test_record(&make_record("entry_1", false, "2026-05-01", 1000)).unwrap();
        let records = db.get_records_by_date("2026-05-01").unwrap();
        assert_eq!(records.len(), 1);
        let empty = db.get_records_by_date("2026-06-01").unwrap();
        assert!(empty.is_empty());
    }

    #[test]
    fn test_delete_records_by_entry() {
        let db = setup_test_db();
        db.insert_test_record(&make_record("entry_1", true, "2026-05-01", 1000)).unwrap();
        db.insert_test_record(&make_record("entry_2", true, "2026-05-01", 1000)).unwrap();
        db.delete_records_by_entry("entry_1").unwrap();
        assert_eq!(db.get_records_by_entry("entry_1", 10).unwrap().len(), 0);
        assert_eq!(db.get_records_by_entry("entry_2", 10).unwrap().len(), 1);
    }

    #[test]
    fn test_consecutive_failure_count() {
        let db = setup_test_db();
        db.insert_test_record(&make_record("entry_1", false, "2026-05-01", 1000)).unwrap();
        db.insert_test_record(&make_record("entry_1", false, "2026-05-02", 2000)).unwrap();
        db.insert_test_record(&make_record("entry_1", true, "2026-05-03", 3000)).unwrap();
        db.insert_test_record(&make_record("entry_1", false, "2026-05-04", 4000)).unwrap();
        assert_eq!(db.get_consecutive_failure_count("entry_1", "2026-05-04").unwrap(), 1);
        assert_eq!(db.get_consecutive_failure_count("entry_1", "2026-05-02").unwrap(), 2);
        assert_eq!(db.get_consecutive_failure_count("entry_1", "2026-05-03").unwrap(), 0);
        assert_eq!(db.get_consecutive_failure_count("nonexistent", "2026-05-04").unwrap(), 0);
    }
}