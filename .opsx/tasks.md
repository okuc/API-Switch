# Tasks: Model Auto-Test & Share Import

## Wave 1: Foundation (5 tasks - parallel)

### T1: Database Schema + Migration
- **File**: `src-tauri/src/database/schema.rs`
- **Add**: `model_test_records` table definition
- **Add**: Migration function for new table
- **Test**: Run migration, verify table created

### T2: Config Keys
- **File**: `src-tauri/src/database/dao/config_dao.rs`
- **Add**: `auto_test_enabled`, `auto_test_cron`, `consecutive_failure_days`
- **Add**: getters/setters for new keys
- **Test**: Read/write new config values

### T3: ModelTestRecord Type + DAO
- **File**: `src-tauri/src/database/dao/model_test_dao.rs` (new)
- **Add**: `ModelTestRecord` struct
- **Add**: CRUD operations (insert, query by entry, query recent, delete old)
- **Test**: Unit tests for DAO operations

### T4: Model Grouping Engine
- **File**: `src-tauri/src/services/model_grouping.rs` (new)
- **Add**: `classify_model()` function
- **Add**: `classify_models()` function
- **Test**: Unit tests covering all grouping rules

### T5: Config Key DAO Extension
- **File**: `src-tauri/src/database/dao/config_dao.rs` or new file
- **Add**: Read/write for `auto_test_cleanup_enabled`, `auto_test_repair_enabled`
- **Test**: Config persistence

---

## Wave 2: Core Services (4 tasks - sequential)

### T6: Single Model Test Service
- **File**: `src-tauri/src/services/model_test_service.rs` (new)
- **Add**: `test_single_model()` function
- **Add**: Integration with existing `test_chat` command
- **Add**: Record results to database
- **Test**: Test existing entries, verify records saved

### T7: Cron-based Auto-Test Scheduler
- **File**: `src-tauri/src/services/model_test_service.rs`
- **Add**: Scheduler state management (start/stop/status)
- **Add**: Cron parsing and scheduling logic
- **Add**: Background task that triggers tests
- **Test**: Start/stop scheduler, verify periodic execution

### T8: Consecutive Failure Detection + Auto Cleanup
- **File**: `src-tauri/src/services/auto_cleanup_service.rs` (new)
- **Add**: `run_cleanup()` function
- **Add**: Query consecutive failure days from config
- **Add**: Delete test records (older than 30 days)
- **Add**: Delete entries with N consecutive failure days
- **Test**: Mock failure data, verify cleanup

### T9: Channel Auto Repair
- **File**: `src-tauri/src/services/auto_cleanup_service.rs`
- **Add**: `repair_channels()` function
- **Add**: Fetch models when channel has no models
- **Add**: Test new models, delete channel if all fail
- **Test**: Create empty channel, verify repair

---

## Wave 3: Backend Commands (3 tasks - sequential)

### T10: model_test Tauri Commands
- **Files**: `src-tauri/src/commands/model_test.rs` (new)
- **Add**: `run_model_test`, `run_all_tests`, `get_test_records`, `get_cleanup_report`
- **Register**: Add to `commands/mod.rs` and `lib.rs`
- **Test**: Invoke commands, verify responses

### T11: Scheduler Control Commands
- **Files**: `src-tauri/src/commands/scheduler_cmd.rs` (new)
- **Add**: `start_auto_scheduler`, `stop_auto_scheduler`, `get_scheduler_status`
- **Register**: Add to `commands/mod.rs` and `lib.rs`
- **Test**: Control scheduler, verify status

### T12: Share Import Service
- **File**: `src-tauri/src/services/share_import_service.rs` (new)
- **Add**: `parse_share_message()` - regex parsing
- **Add**: `parse_with_ai()` - AI fallback using existing channel
- **Add**: `auto_import()` - create channel, fetch models, test, import
- **Test**: Parse sample messages, verify import

---

## Wave 4: Frontend Pages (3 tasks - parallel)

### T13: AutoTestPage
- **File**: `src/pages/AutoTestPage.tsx` (new)
- **Add**: Status card (scheduler running, next run time)
- **Add**: Config panel (cron input, failure days)
- **Add**: Action buttons (test all, run cleanup)
- **Add**: Results table with filtering
- **Add**: API calls in `src/lib/api.ts`
- **Test**: UI interaction with Playwright

### T14: ShareImportPage
- **File**: `src/pages/ShareImportPage.tsx` (new)
- **Add**: Text area for pasting messages
- **Add**: Parse button and preview panel
- **Add**: Model select dropdown
- **Add**: Import button and result display
- **Add**: API calls in `src/lib/api.ts`
- **Test**: UI interaction with Playwright

### T15: Navigation + i18n
- **Files**: `src/App.tsx`, `src/features/shell/MainShell.tsx`
- **Add**: Lazy load AutoTestPage and ShareImportPage
- **Add**: Navigation entries for new pages
- **Add**: i18n translations (zh/en)
- **Test**: Navigation works, translations display

---

## Final Verification (4 parallel tasks)

### F1: Plan Compliance Audit
- Verify all requirements implemented
- Check no unauthorized modifications

### F2: Code Quality Review
- Run `cargo check`, `cargo test`, `pnpm typecheck`
- Review new code for unwrap(), error handling

### F3: Manual QA
- Test AutoTestPage interactions
- Test ShareImportPage parsing/import
- Verify cleanup and repair flows

### F4: Scope Fidelity Check
- Verify 6 requirements met
- Check no scope creep

---

## Dependencies

- T1 → T3 (schema needed for DAO)
- T3 → T6 (DAO needed for service)
- T6 → T7 (service needed for scheduler)
- T7 → T8 (scheduler triggers cleanup)
- T8 → T9 (cleanup triggers repair)
- T6,T8,T9 → T10 (all services needed for commands)
- T7,T10 → T11 (scheduler + commands)
- T4,T6,T12 → T12 (grouping + test service needed)
- T10,T11,T12 → T13,T14,T15 (commands needed for frontend)
- All → F1-F4 (final verification)
