//! Model Test Service - single model testing with result recording
//!
//! Tests individual API entries and records results to model_test_records table.

use crate::database::dao::ModelTestRecord;
use crate::database::{Database, ApiEntry, Channel};
use crate::error::AppError;
use crate::proxy::protocol::get_adapter;
use crate::AppState;
use std::time::Instant;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use chrono::Timelike;

#[derive(Debug, Clone, serde::Serialize)]
pub struct ModelTestResult {
    pub success: bool,
    pub latency_ms: i64,
    pub error_message: Option<String>,
}

/// Scheduler state holder for managing the cron-based auto-test loop.
#[derive(Clone)]
pub struct SchedulerState {
    pub running: Arc<AtomicBool>,
}

impl SchedulerState {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }
}

/// Test a single model entry and record the result.
pub async fn test_single_model(db: &Database, entry_id: &str) -> Result<ModelTestResult, AppError> {
    let entries = db.get_entries_for_routing_all()?;
    let entry = entries
        .iter()
        .find(|e| e.id == entry_id)
        .ok_or_else(|| AppError::NotFound(format!("Entry {entry_id} not found")))?
        .clone();
    let channel = db.get_channel(&entry.channel_id)?;

    let adapter = get_adapter(&channel.api_type);
    let url = adapter.build_chat_url(&channel.base_url, &entry.model);

    let mut upstream_body = serde_json::json!({
        "model": entry.model,
        "messages": [{"role": "user", "content": "hi"}],
        "stream": false,
    });
    adapter.transform_request(&mut upstream_body, &entry.model);

    let client = match reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .danger_accept_invalid_certs(true)
        .build()
    {
        Ok(client) => client,
        Err(e) => {
            let error_msg = format!("HTTP client: {}", e);
            let _ = record_test_result(db, &entry, &channel, false, 0, &error_msg);
            return Ok(ModelTestResult { success: false, latency_ms: 0, error_message: Some(error_msg) });
        }
    };

    let request = adapter.apply_auth(client.post(&url), &channel.api_key).json(&upstream_body);
    let start = Instant::now();
    let response = match request.send().await {
        Ok(response) => response,
        Err(e) => {
            let latency_ms = start.elapsed().as_millis() as i64;
            let error_msg = format!("network_error: {}", e);
            let _ = record_test_result(db, &entry, &channel, false, latency_ms, &error_msg);
            return Ok(ModelTestResult { success: false, latency_ms, error_message: Some(error_msg) });
        }
    };

    let latency_ms = start.elapsed().as_millis() as i64;
    let status_code = response.status().as_u16();
    if !response.status().is_success() {
        let _ = response.text().await;
        let error_msg = format!("http_{}", status_code);
        let _ = record_test_result(db, &entry, &channel, false, latency_ms, &error_msg);
        return Ok(ModelTestResult { success: false, latency_ms, error_message: Some(error_msg) });
    }

    let body = match response.text().await {
        Ok(body) => body,
        Err(e) => {
            let error_msg = format!("response_read_error: {}", e);
            let _ = record_test_result(db, &entry, &channel, false, latency_ms, &error_msg);
            return Ok(ModelTestResult { success: false, latency_ms, error_message: Some(error_msg) });
        }
    };

    if body.trim().is_empty() {
        let _ = record_test_result(db, &entry, &channel, false, latency_ms, "empty_response");
        return Ok(ModelTestResult { success: false, latency_ms, error_message: Some("empty_response".to_string()) });
    }

    let parsed = serde_json::from_str::<serde_json::Value>(&body).ok();
    let has_content = parsed.as_ref()
        .and_then(|v| v.get("choices"))
        .and_then(|v| v.as_array())
        .map(|a| !a.is_empty())
        .unwrap_or(false);

    if !has_content {
        let _ = record_test_result(db, &entry, &channel, false, latency_ms, "no_choices");
        return Ok(ModelTestResult { success: false, latency_ms, error_message: Some("no_choices".to_string()) });
    }

    let _ = record_test_result(db, &entry, &channel, true, latency_ms, "");
    Ok(ModelTestResult { success: true, latency_ms, error_message: None })
}

fn record_test_result(db: &Database, entry: &ApiEntry, channel: &Channel, success: bool, latency_ms: i64, error_message: &str) -> Result<(), AppError> {
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let now = chrono::Utc::now().timestamp();
    let record = ModelTestRecord {
        id: 0,
        entry_id: entry.id.clone(),
        channel_id: channel.id.clone(),
        model: entry.model.clone(),
        group_name: entry.group_name.clone().unwrap_or_else(|| "other".to_string()),
        success,
        latency_ms,
        error_message: error_message.to_string(),
        test_date: today,
        created_at: now,
    };
    db.insert_test_record(&record)?;
    Ok(())
}

// --- Cron-based Scheduler ---

/// Parse a 5-field cron expression and return the next sleep duration in seconds.
/// Format: minute hour day-of-month month day-of-week (all * or single number).
/// Minimal parser - supports "* * * * *", "0 * * * *", "0 */6 * * *" etc.
fn parse_cron_next_interval_secs(expression: &str) -> u64 {
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.len() < 2 {
        return 3600; // default 1 hour
    }

    let now = chrono::Utc::now();
    // Parse hour field
    let current_hour = now.hour() as i32;
    let current_min = now.minute() as i32;

    let hour_part = parts[1];
    let min_part = parts[0];

    // Handle "*/N" pattern for hours
    if hour_part.starts_with("*/") {
        if let Ok(interval) = hour_part[2..].parse::<i32>() {
            if interval > 0 && interval < 24 {
                let next_hour = ((current_hour / interval) + 1) * interval;
                if next_hour < 24 {
                    let secs = ((next_hour - current_hour) as i64 * 3600) - (current_min as i64 * 60);
                    return secs.max(60) as u64;
                }
            }
        }
    }

    // Handle exact hour "H"
    if let Ok(hour) = hour_part.parse::<i32>() {
        let mut secs = if hour > current_hour {
            ((hour - current_hour) as i64 * 3600) - (current_min as i64 * 60)
        } else {
            ((24 - current_hour + hour) as i64 * 3600) - (current_min as i64 * 60)
        };
        // Adjust for minute part
        if let Ok(min) = min_part.parse::<i32>() {
            if hour > current_hour || (hour == current_hour && min > current_min) {
                secs += (min - current_min) as i64 * 60;
            } else if hour == current_hour && min > current_min {
                secs = (min - current_min) as i64 * 60;
            }
        }
        return secs.max(60) as u64;
    }

    // Default: check every hour
    3600
}

/// Start the scheduler in a background tokio task.
/// Returns a SchedulerState handle to control the running state.
pub fn start_scheduler(state: &AppState, scheduler_state: Arc<SchedulerState>) {
    if scheduler_state.is_running() {
        return;
    }
    scheduler_state.running.store(true, Ordering::SeqCst);

    let db = state.db.clone();
    let running = scheduler_state.running.clone();

    tokio::spawn(async move {
        log::info!("Auto-test scheduler started");
        loop {
            if !running.load(Ordering::SeqCst) {
                log::info!("Auto-test scheduler stopped");
                break;
            }

            // Read cron config from database
            let (cron_expr, failure_days) = match db.get_auto_test_config() {
                Ok(cfg) => (cfg.cron.clone(), cfg.failure_days as i64),
                Err(e) => {
                    log::warn!("Scheduler: failed to read config: {}", e);
                    tokio::time::sleep(tokio::time::Duration::from_secs(3600)).await;
                    continue;
                }
            };

            let interval_secs = parse_cron_next_interval_secs(&cron_expr);
            tokio::time::sleep(tokio::time::Duration::from_secs(interval_secs)).await;

            if !running.load(Ordering::SeqCst) {
                break;
            }

            // Run tests for all entries
            log::info!("Auto-test scheduler: running tests");
            let entries = match db.get_entries_for_routing_all() {
                Ok(entries) => entries,
                Err(e) => {
                    log::warn!("Scheduler: failed to list entries: {}", e);
                    continue;
                }
            };

            for entry in &entries {
                if !running.load(Ordering::SeqCst) {
                    break;
                }
                match test_single_model(&db, &entry.id).await {
                    Ok(result) => {
                        if !result.success {
                            log::warn!("Scheduler: {} failed - {}", entry.model, result.error_message.unwrap_or_default());
                        }
                    }
                    Err(e) => {
                        log::warn!("Scheduler: {} error - {}", entry.model, e);
                    }
                }
            }

            // Run cleanup after all tests
            match crate::services::auto_cleanup_service::check_and_cleanup(&db, failure_days) {
                Ok(report) => {
                    if !report.deleted_entries.is_empty() {
                        log::info!("Scheduler cleanup: deleted {} entries", report.deleted_entries.len());
                    }
                    if !report.cleaned_entries.is_empty() {
                        log::info!("Scheduler cleanup: cleaned {} entries", report.cleaned_entries.len());
                    }
                }
                Err(e) => {
                    log::warn!("Scheduler: cleanup error - {}", e);
                }
            }
        }
    });
}

/// Stop the scheduler by setting the running flag to false.
pub fn stop_scheduler(state: &SchedulerState) {
    state.running.store(false, Ordering::SeqCst);
    log::info!("Auto-test scheduler stop requested");
}