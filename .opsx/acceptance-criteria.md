# Acceptance Criteria

## Requirement Verification

### Req-1: Model Test Records
- [ ] New table `model_test_records` exists in database
- [ ] Test results (success/failure, latency, timestamp) are recorded
- [ ] Records can be queried by entry_id
- [ ] Old records (>30 days) can be deleted

### Req-2: Scheduled Auto-Test
- [ ] Cron expression can be configured via settings
- [ ] Scheduler can be started/stopped
- [ ] Tests run automatically based on cron schedule
- [ ] All enabled models are tested

### Req-3: Auto Cleanup
- [ ] Consecutive failure days is configurable (not hardcoded)
- [ ] Failed models are deleted after N consecutive failure days
- [ ] Only test records are deleted if there is a success within N days
- [ ] Cleanup can be triggered manually

### Req-4: Channel Auto Repair
- [ ] Channels with no models are detected
- [ ] Models are re-fetched for empty channels
- [ ] Channels are deleted if no models can be fetched
- [ ] Channels are deleted if all fetched models fail testing

### Req-5: Model Grouping
- [ ] Models are classified into auto/code/fast/other groups
- [ ] Classification is based on model name patterns
- [ ] New models are automatically grouped
- [ ] Group information is stored/displayed

### Req-6: Share Import
- [ ] User can paste share message in text area
- [ ] Base URL is extracted from message
- [ ] API key is extracted from message (masked in UI)
- [ ] Models are extracted from message
- [ ] AI parsing fallback works when regex fails
- [ ] Channel is created automatically
- [ ] Models are tested and imported
- [ ] Import results are displayed

## Functional Tests

### Test-1: Database Schema
```bash
# Verify table exists
cargo sqlite3 api-switch.db ".schema model_test_records"
# Expected: CREATE TABLE model_test_records (...
```

### Test-2: Config Keys
```bash
# Write and read config
# Expected: Values persist correctly
```

### Test-3: Model Test Service
```bash
# Call test command
cargo tauri invoke run_model_test --entry-id 1
# Expected: Returns test result with latency_ms
```

### Test-4: Scheduler
```bash
# Start scheduler
cargo tauri invoke start_auto_scheduler
# Check status
cargo tauri invoke get_scheduler_status
# Expected: running: true
```

### Test-5: Cleanup
```bash
# Run cleanup manually
cargo tauri invoke get_cleanup_report
# Expected: Returns CleanupReport with counts
```

### Test-6: Grouping
```bash
# Test classification
# Expected:
#   "gpt-4o" -> "code"
#   "claude-3-opus" -> "auto"
#   "gpt-4o-mini" -> "fast"
#   "unknown-model" -> "other"
```

### Test-7: Share Import (Backend)
```bash
# Parse message
cargo tauri invoke parse_share_message --text "URL: https://api.example.com Key: sk-123 Model: gpt-4o"
# Expected: Returns ParsedShareInfo with extracted data
```

### Test-8: Frontend - AutoTestPage
- [ ] Page loads without errors
- [ ] Status card shows scheduler status
- [ ] Config inputs are editable
- [ ] Save button works
- [ ] "Test All" button triggers test
- [ ] Results table displays data

### Test-9: Frontend - ShareImportPage
- [ ] Page loads without errors
- [ ] Text area accepts input
- [ ] Parse button triggers parsing
- [ ] Preview shows extracted data
- [ ] Import button triggers import
- [ ] Results are displayed

### Test-10: Navigation
- [ ] New pages appear in navigation
- [ ] Clicking navigates to correct page
- [ ] i18n shows correct labels (zh/en)

## Build Verification

### Rust Build
```bash
cargo check
# Expected: No errors

cargo test
# Expected: All tests pass (including new tests)
```

### Frontend Build
```bash
pnpm typecheck
# Expected: No type errors

pnpm build:renderer
# Expected: Build succeeds
```

### Integration
```bash
# Full build
pnpm build
# Expected: EXE file generated successfully
```

## Non-Functional Requirements

### Performance
- [ ] Scheduler does not block main thread
- [ ] Tests run asynchronously
- [ ] Cleanup runs in background

### Reliability
- [ ] Failed tests do not crash application
- [ ] Database operations use transactions
- [ ] AI parsing has regex fallback

### Security
- [ ] API keys are masked in UI
- [ ] No hardcoded values (all configurable)
- [ ] Configuration requires save confirmation

## Visual Checkpoints

### AutoTestPage
- Status card: Shows green when running, gray when stopped
- Config panel: Cron input, slider for failure days
- Results table: Green rows for success, red for failure

### ShareImportPage
- Text area: Placeholder shows example format
- Preview: Masked API key shows "sk-****"
- Import button: Disabled until parse completes
