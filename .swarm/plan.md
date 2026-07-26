<!-- PLAN_HASH: 1pcya12ppxoyl -->
# Al-Karimah AI Agent Terminal UI
Swarm: default
Phase: 1 [COMPLETE] | Updated: 2026-05-28T07:42:10.052Z

---
## Phase 1: Setup: Fix ratatui feature dan buat AI Agent UI [COMPLETE]
- [x] 1.0: Fix Cargo.toml: ubah ratatui features dari ["termwiz"] ke ["crossterm"] agar CrosstermBackend bisa digunakan (existing TUI juga membutuhkan ini) [SMALL]
- [x] 1.1: Buat file src/tui/agent.rs — implementasi AI agent-style chat UI dengan ratatui. Fitur: header 'al-karimah' dengan aksen cyan, area chat messages dengan scroll ke bawah otomatis, input bar dengan prompt '> ', welcome message dari assistant, user message muncul saat Enter, assistant reply placeholder 'Maaf, saya masih dalam tahap pengembangan...', Ctrl+Q untuk quit, Esc untuk clear input [MEDIUM]
- [x] 1.2: Update src/tui/mod.rs — tambahkan pub mod agent untuk mengekspos modul agent [SMALL]
- [x] 1.3: Update src/main.rs — tambahkan subcommand Agent di enum Commands yang memanggil tui::agent::run_agent_ui() [SMALL]
