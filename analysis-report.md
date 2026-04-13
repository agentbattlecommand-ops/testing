# StealthForge Analysis Report

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Analyzer Conversation (1 turns)

[19:34] system: Mission: hi there! I am David and i have a dream! Help me build the perfect persoanl secretery - she will be powered by qwen 3 8b - she should be able to give the current time. take notes. creatte and manage my TODO list.
[19:35] analyzer: **✅ Analyzer Agent Online**

Hello David! I'm excited to help you build your perfect personal secretary — "she" powered by **Qwen3 8B**.

This is a greenfield project. Before we write any code, I need to lock down the exact scope, architecture, and technical decisions.

### Proposed Default Specification (v1)

**Core Concept**
- Name: **"Elara"** — your intelligent personal secretary (female persona)
- Primary interface: **TUI (Terminal User Interface)** — clean, fast, always-available chat experience
- Language: **Rust**
- LLM: **Qwen3-8B** (via Ollama)
- Storage: **SQLite** (persistent notes + todos)
- Architecture: Tool-calling agent (LLM can call real functions for time, notes, and todos)

**Key Capabilities (MVP)**
- Tell current time (with timezone awareness)
- Take notes (with timestamps, tagging, search)
- Full TODO management (add, list, complete, delete, prioritize, due dates)
- Persistent memory across sessions
- Clear personality as a professional, slightly warm secretary

**Proposed Tech Stack (Concrete)**
- **UI**: `ratatui` + `crossterm` + `tui-input`
- **LLM Client**: `ollama-rs` (with tool calling support)
- **Storage**: `sqlx` + SQLite (with proper migrations)
- **Date/Time**: `chrono` + `chrono-tz`
- **Serialization**: `serde`
- **Async runtime**: `tokio`
- **Error handling**: `anyhow` + `thiserror`
- **Project structure**:
  ```bash
  elara/
  ├── src/
  │   ├── main.rs
  │   ├── app.rs
  │   ├── elara.rs (core brain + personality)
  │   ├── tools/          # time.rs, notes.rs, todos.rs
  │   ├── storage/
  │   ├── llm/
  │   └── ui/
  ├── migrations/
  └── data/notes.db
  ```

**Acceptance Criteria (Draft)**
1. Elara greets with personality and remembers context
2. `what time is it?` → accurate current time
3. Can create, list, search, and delete notes
4. Can create, list (with due dates), complete, and delete todos
5. All data persists between restarts
6. Uses real tool calling (not hallucinated actions)
7. Runs smoothly on modest hardware with Qwen3-8B

---

**Now I need your input, David.**

Please reply with **explicit confirmation or adjustments** on the following:

1. **Interface**: Do you want **TUI** (as proposed), or would you prefer a simple CLI REPL, or even a web UI (with egui or axum + HTMX)?
2. **Model**: Confirm **Qwen3-8B** (or is it Qwen2.5-7B/14B?). Should we default to `qwen3:8b` in Ollama?
3. **Personality**: Do you like the name "Elara"? Any specific tone, strictness, humor level, or name preference?
4. **Storage**: SQLite good, or would you prefer simple JSON files?
5. **Scope**: Should we add any of these in v1?
   - Voice input/output
   - Calendar integration
   - Email/SMS summaries
   - Reminders with desktop notifications

Just reply with something like:
> "TUI is good. Name is perfect. Use SQLite. Add desktop notifications. Let's go with this stack."

Or adjust anything you want.

I'm ready when you are. Let's make her perfect.
[19:44] user: 1. TUI. 2. yes. qwen38b 3. Yes. humor level - hitchiker guide to the galaxy. 4. Sqllite. 5. yes to all

## Refined Mission

FINAL REFINED MISSION

Original: hi there! I am David and i have a dream! Help me build the perfect persoanl secretery - she will be powered by qwen 3 8b - she should be able to give the current time. take notes. creatte and manage my TODO list.

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Conversation summary: Mutual understanding reached after 1 turns.