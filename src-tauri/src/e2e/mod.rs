//! End to end on a real model: the whole backend (composition root, commands over IPC,
//! SQLite, git, the shell and the agent loop) on Tauri's mock runtime, in a temporary data
//! folder and a temporary project. API keys stay in memory: nothing touches the keychain.
//!
//! Ignored by default, because they need Ollama running: `pnpm test:e2e` runs them.
//! `CYRANO_E2E_MODEL` picks the model (`ollama/gemma4:e4b` when it is not set), and
//! `CYRANO_E2E_PICTURE_MODEL` the one asked about pictures (`ollama/gemma4:26b`).

mod attachments;
mod background_commands;
mod branches;
mod commits;
mod files;
mod instructions;
mod interrupted;
mod long_context;
mod models;
mod modes;
mod permissions;
mod plugins;
mod queue;
mod rewind_and_fork;
mod setup;
mod skills;
mod stop;
mod subagents;
mod tasks;
mod unusual_projects;
mod usage;
mod worktree;
