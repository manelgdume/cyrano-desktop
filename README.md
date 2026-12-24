<img src="docs/logo.svg" alt="" width="72">

# Cyrano

A desktop app to run several coding agents at once, each on its own branch, with the models you
choose. It runs on your machine and needs no account.

> **Status:** early development, with no release yet. It is developed on Windows. The code covers
> macOS and Linux too, but the app has not been tried there.

## What it does

- **Agents in parallel.** Each one works in its own git worktree, so they don't step on each other
  or on you.
- **Subagents.** An agent can hand part of its work to others: several at once to investigate, and one
  at a time to edit.
- **Three modes.** *Ask* investigates and answers, *plan* proposes, and *agent* changes files.
- **You decide what runs.** Edits, commands and plugin tools wait for your approval, unless you
  always allow them.
- **Rewind and fork.** Go back to an earlier prompt, files included, or start another agent from it.
- **Review and commit.** See the changes, edit them, and use git without leaving the app.
- **Your models.** Anthropic, OpenAI, Google, xAI, DeepSeek, OpenRouter, Ollama, LM Studio, or any
  OpenAI-compatible server.
- **What it costs.** See what each session, provider and model spends, in Settings › Usage.
- **Plugins.** Well-known MCP servers a click away, a search in the official registry, or your own,
  with its keys. Hooks: your own commands when an agent starts, uses a tool, needs you or finishes.
- **Skills.** Instructions the agent reads when it needs them. Write them, or import them from GitHub or
  a folder: any with a `SKILL.md`, the format of Claude, Codex and others.

The interface is in English and Spanish.

## Run it from the source

You need:

- [Rust](https://rustup.rs): the version in `rust-toolchain.toml` installs itself.
- [Node.js](https://nodejs.org) 22 and [pnpm](https://pnpm.io/installation) 12.
- [What Tauri needs](https://v2.tauri.app/start/prerequisites/) on your system.
- Git. The GitHub CLI (`gh`) is optional, to see and open pull requests.

```sh
pnpm install
pnpm dev
```

Then add the key of a provider in Settings › Models, or start Ollama. `pnpm build` makes an installer.

## Your data

Everything stays on your computer, except what is sent to the services you use: the model providers,
the MCP servers you install and your git remotes. The Plugins page searches the official MCP
registry when you type in it, and downloads a skill from its repository when you import or update it.
To work out what the models cost, the prices of [models.dev](https://models.dev) are downloaded at most
once a day; nothing about you or your use is sent.
**Cyrano sends no telemetry.**

| What | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Sessions, settings and worktrees | `%APPDATA%\dev.cyrano.app` | `~/Library/Application Support/dev.cyrano.app` | `~/.local/share/dev.cyrano.app` |
| Log of the last days | `%LOCALAPPDATA%\dev.cyrano.app\logs` | `~/Library/Logs/dev.cyrano.app` | `~/.local/share/dev.cyrano.app/logs` |

API keys and plugin secrets are kept in the keychain of the system.

## Read before you use it

An agent runs commands on your computer **with your own permissions, and with no sandbox**. Read
[SECURITY.md](SECURITY.md) before you let one work without asking.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to test a change and how the code is written, and
[docs/architecture.md](docs/architecture.md) how it is organised.

## License

[MIT](LICENSE)
