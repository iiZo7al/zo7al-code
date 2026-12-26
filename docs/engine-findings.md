# Engine findings (OpenCode 2.6.7), proved by `node tests/engine.mjs`

- Basic auth, user `opencode`, password from `OPENCODE_PASSWORD`. Bearer is refused.
- `XDG_*` variables isolate config, data, state and cache on Windows.
- **Subagents ignore the parent's rules.** `general` wrote files in an ask-first chat. So every agent gets one strict ruleset (`engine/modes.json`) and Rust answers each request from the root chat's mode.
- **Project config can run code** (MCP commands, plugins) just by opening a folder. `OPENCODE_CONFIG_PROJECT_DISABLE=1` stays on. AGENTS.md goes in as a text instruction entry instead.
- The engine does not notice a shell redirect to a path outside the project, so Rust checks commands itself.
- Its credential store is plain text. API keys therefore stay in Windows Credential Manager and are passed as environment variables. Subscription sign-ins stay in the engine database.
- Claude Agent is documented to use the engine's tools and permissions. Not proved here: Claude Code is not installed on the build machine.
- Free models from the `opencode` provider work without an account.
- Plugins (Claude Code format) are read by `src-tauri/src/plugins.rs`, not by the engine. Skills, commands, agents and MCP entries are taken; hooks are never run.

- OpenAI has two sign-ins in one provider: `chatgpt-token-sharing` (ChatGPT) and `chatgpt-browser` (Codex; the engine labels it legacy). Several can be stored, one is active (`credential/{id}/activate`).
- The engine finds Claude Code through `OPENCODE_CLAUDE_PATH`, else the PATH. A freshly started engine answers 404 for `claude-agent` for some seconds.
