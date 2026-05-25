//! Auto Cleanup Service - detects consecutive failures and cleans up entries
//!
//! Walks all API entries, checks consecutive failure days against configured threshold,
//! and either deletes test records (with success) or deletes entry + records (all failures).

use crate::database::Database;
use crate::error::AppError;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct CleanupReport {
    pub deleted_entries: Vec<String>,
    pub cleaned_entries: Vec<String>,
}

/// Check all entries for consecutive failures and perform cleanup.
///
/// For each entry:
/// - If all recent days (up to failure_days threshold) are failures → delete entry and records
/// - If latest day has a success → keep entry, only delete old records
pub fn check_and_cleanup(db: &Database, failure_days: i64) -> Result<CleanupReport, AppError> {
    let mut report = CleanupReport::default();
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();

    // Get all entries
    let entries = db.list_entries()?;

    for entry in &entries {
        // Check consecutive failures from today backward
        let consecutive_failures =
            db.get_consecutive_failure_count(&entry.id, &today)?;

        if consecutive_failures >= failure_days as i32 {
            // All days are failures - delete entry and test records
            let _ = db.delete_records_by_entry(&entry.id);
            let _ = db.toggle_entry(&entry.id, false);
            // Try to delete the entry
            if db.delete_entry(&entry.id).is_ok() {
                report.deleted_entries.push(format!(
                    "{} ({}) - {} consecutive failures",
                    entry.model, entry.id, consecutive_failures
                ));
            }
        } else if consecutive_failures > 0 {
            // Has both failures and successes - just clean up old test records
            // Delete records older than failure_days
            if let Ok(deleted) = db.delete_old_test_records(failure_days) {
                if deleted > 0 {
                    report.cleaned_entries.push(format!(
                        "{} ({}) - deleted {} old records",
                        entry.model, entry.id, deleted
                    ));
                }
            }
        }
    }

    Ok(report)
}