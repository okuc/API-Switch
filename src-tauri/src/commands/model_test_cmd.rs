// [CUSTOM] model_test_cmd - auto-test feature command handlers

use crate::database::dao::ModelTestRecord;
use crate::services::model_test_service;
use crate::AppState;
use tauri::State;

#[tauri::command]
pub async fn run_model_test(
    state: State<'_, AppState>,
    entry_id: String,
) -> Result<model_test_service::ModelTestResult, crate::AppError> {
    let db = state.db.clone();
    model_test_service::test_single_model(&db, &entry_id).await
}

#[tauri::command]
pub fn get_model_test_records(
    state: State<'_, AppState>,
    entry_id: String,
    limit: Option<i64>,
) -> Result<Vec<ModelTestRecord>, crate::AppError> {
    let db = &state.db;
    db.get_records_by_entry(&entry_id, limit.unwrap_or(100))
}

#[tauri::command]
pub fn start_auto_test_scheduler(
    state: State<'_, AppState>,
) -> Result<(), crate::AppError> {
    model_test_service::start_scheduler(&state, state.scheduler_state.clone());
    Ok(())
}

#[tauri::command]
pub fn stop_auto_test_scheduler(
    state: State<'_, AppState>,
) -> Result<(), crate::AppError> {
    model_test_service::stop_scheduler(&state.scheduler_state);
    Ok(())
}
