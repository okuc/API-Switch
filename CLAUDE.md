# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

MY API Switch is a personal AI API management & forwarding hub built as a Tauri v2 desktop app. It manages multiple AI API providers (OpenAI, Anthropic, Google Gemini, Azure, Custom) through a single endpoint with automatic failover, circuit breaking, and model grouping.

This is a **fork** of the original [API Switch](https://github.com/wang1970/API-Switch) — new custom features are developed on the `custom-base` branch following the fork workflow in `DEVELOPMENT_WORKFLOW.md`.

## Dev Commands

```bash
pnpm dev                  # Full Tauri dev (Vite + cargo build)
pnpm build                # Production build (portable EXE, no installer)
pnpm dev:renderer         # Vite frontend only (port 1420)
pnpm build:renderer       # Vite build only
pnpm build:web-admin      # Build Web Admin SPA (vite.config.web.ts)
pnpm typecheck            # tsc --noEmit
cd src-tauri && cargo check    # Fast Rust compilation check
cd src-tauri && cargo test     # Backend unit tests
cd src-tauri && cargo build    # Full debug build
```

## Architecture

### Backend (`src-tauri/src/`)

```
main.rs → lib.rs::run() → Tauri Builder setup
├── database/           # Mutex<Connection>, WAL mode, lock_conn! macro
│   ├── schema.rs       # 6 tables: channels/api_entries/access_keys/usage_logs/model_test_records/config
│   └── dao/            # channel/api_entry/access_key/usage/config/model_test DAOs
├── commands/           # Tauri invoke handlers: channel/pool/token/usage/config/proxy_cmd/test_chat/cli/limit/admin_cmd/translation
├── services/           # Business logic: channel_service/pool_service/token_service/log_service/model_test_service/model_grouping/auto_cleanup_service/translation_service
├── proxy/              # Axum server (0.0.0.0:port)
│   ├── server.rs       # TcpListener + graceful shutdown via oneshot
│   ├── handlers.rs     # /health, /v1/chat/completions, /v1/models
│   ├── router.rs       # Dual-list (enabled + all entries), fallback chain
│   ├── forwarder.rs    # Failover across entries, SSE (passthrough or transform)
│   ├── circuit_breaker.rs  # 3-state, in-memory only
│   ├── auth.rs         # Bearer token, optional validation
│   └── protocol/       # 5 adapters: openai/claude/gemini/azure/custom + responses
├── admin/              # Web Admin server (separate or combined with proxy)
├── runtime_mode.rs     # Desktop vs headless mode detection
└── state_version.rs    # State version tracking for frontend refresh
```

### Frontend (`src/`)

```
main.tsx → App.tsx (sidebar + page routing)
├── features/           # Domain feature modules
│   ├── channels/       # Channel CRUD, model fetch, model selection
│   ├── pool/           # API entry management (PoolManager)
│   ├── dashboard/      # Stats dashboard (DashboardView)
│   ├── logs/           # Usage log viewer (LogViewer)
│   ├── settings/       # Settings editor (SettingsEditor)
│   ├── tokens/         # Access key management (TokenManager)
│   ├── shell/          # Main layout shell (MainShell)
│   └── translator/     # Translation relay panel
├── components/ui/      # 11 Radix UI primitives
├── components/proxy/   # ProxyToggle + TestChatDialog
├── lib/api.ts          # All invoke() calls (single source of truth for Tauri IPC)
├── lib/utils.ts        # cn() = clsx + tailwind-merge
├── types.ts            # All shared TypeScript types
└── i18n/locales/       # en.json + zh.json
```

## Key Conventions

### Database
- EXE-relative path (`api-switch.db` alongside executable — portable mode)
- `Mutex<Connection>` wrapped via `lock_conn!` macro (not a function)
- `ensure_columns()` migration mechanism for adding columns to existing tables
- Config stored as key-value pairs in `config` table (not columns)

### Proxy
- Custom adapter does **NOT** prepend `/v1` (user includes full path in base_url)
- Claude requires SSE transform (`needs_sse_transform()`); all others use raw byte passthrough
- 504/524 status codes are hardcoded to NEVER retry
- Circuit breaker is in-memory only (not persisted across restarts)

### Frontend
- Path alias: `@/` → `./src/*`
- TanStack React Query only in ChannelPage; all other pages use `useState` + raw `invoke()`
- Theme via CSS variables with oklch colors; dark/light/system
- `noUnusedLocals: false`, `noUnusedParameters: false` in tsconfig

### Testing
- All tests are Rust unit tests inline in source files
- No integration, e2e, or frontend tests
- Tests use `Database::open()` which requires a filesystem path — in-memory testing needs the `open_with_conn` pattern

## Fork Development Workflow

See `DEVELOPMENT_WORKFLOW.md` for the full workflow. Key rules:

1. **`main` is read-only upstream mirror** — never commit directly to `main`
2. **New features = new files** — avoid modifying upstream files; when necessary, mark with `// [CUSTOM] <reason> - <date>`
3. **All conflicts resolved on `custom-base`** — feature branches rebase onto it
4. **Commit messages**: `feat(custom): ...`, `fix(custom): ...`, `chore(custom): ...`
5. **Sync upstream weekly**: `git checkout main && git pull upstream main --ff-only && git push origin main`

## Custom Features (Implemented)

The following custom features have been implemented and integrated into the core:

- **Model Testing & Auto-test Scheduler**: Single model testing, result recording, and a cron-based scheduler (`model_test_service.rs`).
- **Model Grouping**: Automatic classification of models into groups (auto/code/fast/other) for better management (`model_grouping.rs`).
- **Auto-Cleanup**: Automatic disabling/deletion of entries based on consecutive test failures (`auto_cleanup_service.rs`).
- **Persistence**: Dedicated DAO for `model_test_records` and config extensions for auto-test settings.
- **Tauri Integration**: Frontend settings UI for auto-test, API wrappers, and registered Tauri invoke handlers.

### Remaining Work
- Integration of `runModelTest` and `getModelTestRecords` into specific model management views (currently only available via settings/backend).
