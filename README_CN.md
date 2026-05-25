# MY API Switch

> Personal AI API Management & Forwarding Hub

**This project is based on the original work by [wang1970](https://github.com/wang1970/API-Switch). We sincerely thank the original author for the open-source contribution.**

Manage multiple AI API providers through a single endpoint with automatic failover — never go down.

---

## ✨ Features

| Feature | Description |
|---------|-------------|
| **Multi-Provider Routing** | One endpoint for multiple AI providers, auto-match or manually specify models |
| **Never Goes Down** | Set model to `auto` for optimal channel matching; auto-cooldown on failure and switch to next available |
| **One-Click Speed Test** | Test all channels & models sequentially — green response time for success, red ✗ for failure |
| **Smart Circuit Breaker** | Auto-disable unrecoverable models (401/403/410), cooldown skips failed models, auto-recover on success |
| **Auto Channel Calibration** | One-click model fetch with auto API type detection, Base URL correction |
| **Smart Model Pre-selection** | Auto-select models released within 6 months + existing models |
| **Model Grouping** | Auto-classify models into auto/code/fast/other groups |
| **Auto Testing** | Scheduled automatic model testing with history tracking and auto-cleanup |
| **System Tray** | Right-click tray icon to reprioritize models without opening the main window |
| **Bilingual** | UI and user guide support Chinese/English |
| **Portable** | Single EXE file, data stored alongside the executable |

---

## 🚀 Quick Start

1. Download from [Releases](https://github.com/okuc/API-Switch/releases)
2. Run — database is auto-created in the same directory
3. Go to **Channels** to add API providers, fetch and select models
4. Go to **API Management** to view and enable models
5. Point your client's API base URL to `http://127.0.0.1:9090`, set model to `auto` or any specific name

### Client Setup

```
API Base URL: http://127.0.0.1:9090
API Key: anything (enforce validation in Settings if needed)
Model: auto (smart match) or any specific model name
```

---

## 📦 Downloads

| Platform | File |
|----------|------|
| Windows x64 | `my-api-switch-*-windows-x64.exe` |

Visit [Releases](https://github.com/okuc/API-Switch/releases) for the latest version.

---

## 🔧 Supported Providers

| Type | Auth Method | Description |
|------|-------------|-------------|
| OpenAI | Bearer Token | Standard OpenAI API |
| Anthropic | x-api-key | Claude series models, full format conversion |
| Google Gemini | Query Parameter | OpenAI-compatible endpoint |
| Azure OpenAI | api-key Header | Deployment name routing |
| Custom | Bearer Token | Any OpenAI-compatible third-party service |

---

## 🛡️ Fault Tolerance

- **Model Cooldown** — Any upstream failure triggers 300s cooldown; cooled models are skipped in routing
- **Auto Recovery** — Successful request automatically clears cooldown state
- **Auto Disable** — Auto-disable entries on 401/403/410 status codes (configurable in Settings)
- **Failover** — Automatically try the next available channel; returns 502 if all fail
- **Auto Cleanup** — Automatically disable/delete entries after consecutive test failures

---

## 🆕 What's New in v1.0.0

- **Model Test History** — View test history for each model in the API Management page
- **Auto-Test Scheduler** — Configurable scheduled automatic testing (Settings → Auto Test)
- **Model Grouping** — Auto-classify models (auto/code/fast/other), filter by group
- **Channel Auto-Pull** — Auto re-fetch models for empty channels, cleanup if fetch fails
- **Manual Parse & Add** — Parse API keys and models from text input

---

## 🏗️ Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop | Tauri v2 (Rust + Web) |
| Backend | Rust + Axum + SQLite (WAL mode) |
| Frontend | React 19 + TypeScript + Tailwind CSS v4 |
| Protocol Adapters | 5 independent adapter modules |

---

## 📁 File Structure

```
my-api-switch.exe          # Main program (portable)
api-switch.db              # Database (auto-created on first run)
```

All data is stored alongside the executable. Delete both files to completely remove.

---

## 📜 License

[MIT License](LICENSE)

---

## ⭐ Star

If you find it useful, consider giving it a Star on [GitHub](https://github.com/okuc/API-Switch)!

---

## 🙏 Acknowledgments

This software is based on [wang1970/API-Switch](https://github.com/wang1970/API-Switch). We sincerely thank the original author for the open-source contribution.
