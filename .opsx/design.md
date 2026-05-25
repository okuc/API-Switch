# Design: Model Auto-Test & Share Import Workflow

## Core Objective
Build a complete security chain of "auto-test → health detection → auto-cleanup/repair" with AI-driven model share import capability.

## Technical Architecture

### Data Layer
- New database table: `model_test_records` (records test results)
- New config keys for auto-test settings
- Model grouping configuration

### Service Layer
1. **Model Test Service** (`model_test_service.rs`):
   - Test single model (entry_id + messages → success/failure with latency)
   - Record results to database

2. **Auto-Cleanup Service** (`auto_cleanup_service.rs`):
   - Detect consecutive failures (configurable N days)
   - Delete test records + models after N days of failures
   - Channel repair when no models left

3. **Grouping Engine** (`model_grouping.rs`):
   - Auto classification: auto/code/fast/other groups
   - Based on model name patterns and parameter scale

4. **Share Import Service** (`share_import_service.rs`):
   - Parse share messages (regular expressions + AI parsing)
   - Auto-import channels and models

### Command Layer (Tauri)
- New commands: `model_test`, `scheduler_cmd`, `share_import`
- Integration with existing `commands/mod.rs`

### Frontend Layer
- **AutoTestPage** (`src/pages/AutoTestPage.tsx`): 
  - Scheduler control (start/stop)
  - Configuration UI (cron, consecutive failure days)
  - Test result visualization

- **ShareImportPage** (`src/pages/ShareImportPage.tsx`):
  - Paste share message textarea
  - AI parsing preview
  - Auto-import button

## Grouping Rules

Based on model name patterns and parameter scale:

### auto Group (Main Brain)
- opus/pro/ultra/o1/o3/deepseek-reasoner
- High reasoning capability models

### code Group (Worker)
- sonnet/gpt-4o/gpt-4.1-mini/gemini-2.5-flash
- Medium-to-high capability, good for coding

### fast Group (Assistant)
- mini/flash/haiku/distilled/3.5-turbo
- Lightweight, fast, good for retrieval

### other Group
- Models not matching any above patterns

## Workflow Sequence

### Auto-Test Flow
1. **Schedule Trigger** (cron expression, configurable)
2. **Test All Models** (call existing test_chat with each entry)
3. **Record Results** (success/failure, latency, timestamp)
4. **Detect Failures** (check consecutive failure days)
5. **Cleanup Actions**:
   - Delete test records (always)
   - Delete models (if N consecutive failure days)
   - Repair channels (if no models left)

### Share Import Flow
1. **User Input**: Paste share message (textarea)
2. **Parsing**: 
   - AI parsing using existing channel model (primary)
   - Regex fallback (base_url, api_key, model list)
3. **Auto-Test**: Test parsed models
4. **Auto-Group**: Classify models (auto/code/fast/other)
5. **Auto-Import**: Create channel + add models

## Integration Points

### Existing Components
- `test_chat` command (existing test logic)
- `channel_service` (channel creation, model fetching)
- `config_dao` (configuration storage)
- Database schema (add new table)

### New Components
- `model_test_service` (new)
- `auto_cleanup_service` (new)
- `model_grouping` (new)
- `share_import_service` (new)
- Tauri commands (new)
- Frontend pages (new)

## Non-Functional Requirements

### Performance
- Auto-test scheduler should not block main thread
- Test results should be recorded asynchronously
- Cleanup operations should run in background

### Reliability
- Failed tests should not crash the application
- Database operations should use transactions
- Error recovery for AI parsing (fallback to regex)

### Security
- API keys in share messages should be masked in UI
- Configuration changes should require save confirmation
- No hardcoded values - all configurable

## Success Metrics
- Test coverage: all enabled models tested periodically
- Failure detection: consecutive failures detected within 24h
- Cleanup accuracy: only failed models removed
- Import success: 90%+ successful auto-imports
