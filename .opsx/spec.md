# Technical Specification: Model Auto-Test & Share Import

## Database Schema

### New Table: model_test_records
```sql
CREATE TABLE model_test_records (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entry_id INTEGER NOT NULL,
    test_time INTEGER NOT NULL,  -- Unix timestamp
    success BOOLEAN NOT NULL,
    latency_ms INTEGER,
    response_size INTEGER,
    error_message TEXT,
    FOREIGN KEY (entry_id) REFERENCES api_entries(id) ON DELETE CASCADE
);

CREATE INDEX idx_model_test_records_entry_id ON model_test_records(entry_id);
CREATE INDEX idx_model_test_records_test_time ON model_test_records(test_time);
```

### New Config Keys
- `auto_test_enabled` (boolean) - Enable/disable auto-test scheduler
- `auto_test_cron` (string) - Cron expression for test schedule
- `consecutive_failure_days` (integer) - Days to wait before deleting models
- `auto_test_cleanup_enabled` (boolean) - Enable/disable auto-cleanup
- `auto_test_repair_enabled` (boolean) - Enable/disable channel repair

## Rust Types

### ModelTestRecord
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelTestRecord {
    pub id: i64,
    pub entry_id: i64,
    pub test_time: i64,
    pub success: bool,
    pub latency_ms: Option<i64>,
    pub response_size: Option<i64>,
    pub error_message: Option<String>,
}
```

### CleanupReport
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CleanupReport {
    pub tested_entries: i64,
    pub successful_tests: i64,
    pub failed_tests: i64,
    pub deleted_records: i64,
    pub deleted_entries: Vec<i64>,
    pub repaired_channels: Vec<String>,
    pub deleted_channels: Vec<String>,
}
```

## Service Specifications

### ModelTestService (`model_test_service.rs`)
```rust
pub async fn test_single_model(
    db: &mut SqliteConnection,
    entry_id: i64,
    messages: Vec<Message>,
) -> Result<ModelTestResult, ModelTestError>
```

**Algorithm**:
1. Call existing `test_chat` command
2. Record success/failure, latency, response size
3. Save to `model_test_records` table
4. Return `ModelTestResult`

### AutoCleanupService (`auto_cleanup_service.rs`)
```rust
pub async fn run_cleanup(
    db: &mut SqliteConnection,
    app_handle: &AppHandle,
) -> Result<CleanupReport, CleanupError>
```

**Algorithm**:
1. Query config for `consecutive_failure_days`
2. For each entry:
   - Find latest successful test within N days
   - If no success for N days → mark for deletion
3. Delete test records older than 30 days
4. Delete entries marked for deletion
5. Run channel repair (if enabled)

### ModelGroupingEngine (`model_grouping.rs`)
```rust
pub fn classify_model(model_name: &str, owned_by: Option<&str>) -> String
```

**Rules**:
- **auto group**: Contains "opus", "pro", "ultra", "o1", "o3", "deepseek-reasoner"
- **code group**: Contains "sonnet", "gpt-4o", "gpt-4.1-mini", "gemini-2.5-flash"
- **fast group**: Contains "mini", "flash", "haiku", "distilled", "3.5-turbo"
- **other group**: Default fallback

### ShareImportService (`share_import_service.rs`)
```rust
pub async fn parse_share_message(text: &str) -> ParsedShareInfo
pub async fn auto_import(
    info: ParsedShareInfo,
    db: &mut SqliteConnection,
    app_handle: &AppHandle,
) -> Result<ImportResult, ImportError>
```

**Parsing Rules**:
1. Extract base_url (looks like http/https URL)
2. Extract api_key (matches sk-* or api-key pattern)
3. Extract models (after "model:" or "models:")
4. AI parsing fallback (call existing channel with prompt)

## Tauri Commands

### New Module: `model_test.rs`
```rust
#[tauri::command]
async fn run_model_test(entry_id: i64) -> Result<ModelTestResult, String>

#[tauri::command]
async fn run_all_tests(state: tauri::State<'_, AppState>) -> Result<Vec<ModelTestResult>, String>

#[tauri::command]
async fn get_test_records(entry_id: i64, limit: i64) -> Result<Vec<ModelTestRecord>, String>

#[tauri::command]
async fn get_cleanup_report(state: tauri::State<'_, AppState>) -> Result<CleanupReport, String>
```

### New Module: `scheduler_cmd.rs`
```rust
#[tauri::command]
async fn start_auto_scheduler(state: tauri::State<'_, AppState>) -> Result<(), String>

#[tauri::command]
async fn stop_auto_scheduler(state: tauri::State<'_, AppState>) -> Result<(), String>

#[tauri::command]
async fn get_scheduler_status(state: tauri::State<'_, AppState>) -> Result<SchedulerStatus, String>
```

## Frontend Specifications

### AutoTestPage (`src/pages/AutoTestPage.tsx`)
**Components**:
1. StatusCard: Shows scheduler status (running/stopped, next run time)
2. ConfigPanel: Cron input, failure days slider, save button
3. TestButton: "Test All Models" button
4. CleanupButton: "Run Cleanup Now" button
5. ResultsTable: Recent test results with filtering

**API Calls**:
- `invoke("start_auto_scheduler")`
- `invoke("stop_auto_scheduler")`
- `invoke("get_scheduler_status")`
- `invoke("run_all_tests")`
- `invoke("get_cleanup_report")`

### ShareImportPage (`src/pages/ShareImportPage.tsx`)
**Components**:
1. TextArea: Large text area for paste
2. ParseButton: "Parse Message" button
3. PreviewPanel: Shows parsed data (base_url, masked api_key, models)
4. ModelSelect: Dropdown for AI parsing model selection
5. ImportButton: "Import Now" button

**API Calls**:
- `invoke("parse_share_message", { text })`
- `invoke("auto_import", { parsed_info })`

## Error Handling

### Test Failures
- Network errors → retry once, then mark as failure
- Authentication errors → mark as failure, no retry
- Rate limits → exponential backoff

### Cleanup Failures
- Database errors → log and continue with next entry
- Channel repair failures → log and skip

### Import Failures
- Parsing failures → show error in UI, allow manual edit
- Test failures → show which models failed
- Import partial success → show successful vs failed

## Testing Strategy

### Unit Tests
- Model grouping rules (test classification logic)
- Service layer functions
- Tauri command handlers

### Integration Tests
- End-to-end test flow (schedule → test → record → cleanup)
- Share import flow (parse → test → import)
- Database operations (transactions, constraints)

### UI Tests (Playwright)
- AutoTestPage interaction
- ShareImportPage parsing and import
- Configuration saving
