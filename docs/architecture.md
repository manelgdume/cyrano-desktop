# Architecture

Cyrano is a [Tauri](https://v2.tauri.app) app: a Rust backend and a React UI that talk through typed
commands and events.

```
ui/                      React UI
src-tauri/               the app: starts everything and connects the layers
  installer/             what the installers look like
crates/
  infrastructure/        SQLite, git, model providers, terminals… and the commands the UI calls
  application/           use cases: what the user can do
  domain/                entities, rules and the interfaces the rest implements
  shared/                errors, typed ids and small helpers that know nothing of the domain
```

A layer uses only the ones below it. The domain does no input or output: it declares traits, and
`infrastructure` implements them. Only `src-tauri/src/wiring/` knows which implementation goes where.
Inside each layer, every folder is split by subject: `sessions`, `git`, `plugins`…

## The way of a request

Archiving a session, for example:

1. The UI calls `commands.archiveSessionCommand({ … })`.
2. `infrastructure/commands/sessions/archive_session_command.rs` turns the request into the domain's
   types and runs its use case, the only thing it receives.
3. `ArchiveSessionUseCase` does the work through services, repositories and ports.
4. Whatever changed is announced as a `DomainEvent`, which reaches the UI as a Tauri event.
5. An error goes up as a `DomainError` with its kind, and becomes an `IpcError` for the UI.

## What each thing is

| Name | What it does | Where |
| --- | --- | --- |
| Entity | Something with an identity, and its rules | `domain/entities` |
| Value object | Any other value. Closed sets are enums | `domain/value_objects` |
| Port | One thing done outside the app (`CreateBranch`). One trait each | `domain/ports` |
| Repository | Keeps data and gives it back | trait in `domain/repositories` |
| Use case | One thing the user does | `application/use_cases` |
| Service | Logic that several share | `application/services`; without ports, `domain/services` |
| Factory | Picks a service for a value known only while running | `application/factories` |
| Adapter | Implements the ports of one resource (`GitBranchesAdapter`) | `infrastructure/adapters` |
| Client | Talks to a technology and knows no ports (`GitClient`) | `infrastructure/clients` |
| Command | What the UI calls. One per use case | `infrastructure/commands` |

What use cases, services and commands take and give back is in `request/` and `response/`, one struct
per file, and only when there is data.

## How agents work

- A **session** is a conversation with an agent in a project. An **agent run** is what the agent does
  with one prompt: its tool calls, its context and why it ended. The status of a session is computed
  from its last run and never stored. Only `EndAgentRunService` ends a run.
- A stored session is changed only through `UpdateSessionService`, which writes just the fields that
  change: the user and the agent can change it at the same time.
- Each tool of the app is a service (`ReadFileToolService`), and `ToolFactory` picks it by name. Any
  other tool belongs to a plugin.
- **Plugins** are for every session. The ones suggested come with the app (`CuratedPluginsAdapter`);
  the official MCP registry is only asked when the user searches.
- A **skill** is a text and the files that came with it, which are in `skills/<plugin id>` of the data
  folder. The prompt has the name and the description of those read when relevant (`SkillUse`), and the
  agent reads them with `use_skill`; the text of those that are for always is in the prompt. Importing
  one again from the same `SkillSource` updates it.
- A **hook** is a command that runs at a `HookEvent`. One about a tool can be for some tools, or for
  what their command or file has (`MatchHookService`). Only `pre_tool_use` can stop anything. What it
  is about comes in `CYRANO_…` variables (`RunPluginHooksService`), and `CYRANO_RUN_END` has the
  `AgentRunEnd`.
- A **subagent** is a session with a `parent_id`, and its id is that of the `spawn_agent` call that
  started it, so it goes when the call does. `RunSubagentService` runs it in the files of its parent
  while the parent waits. `RunToolCallsService` runs up to four at the same time if they only read. One
  that edits works alone, because they all share the same files. What it asks permission for is shown
  in the session of its parent, and it can not start others.
- The prompt has the instructions of the project, from its `AGENTS.md` and `CLAUDE.md`
  (`ReadProjectInstructionsService`).
- `AskAgentModelService` asks the model for each reply. If the conversation does not fit in its context,
  by an estimate or because the provider says so, `CompactConversationService` has the model summarize
  it. The summary is a `Block::Compaction` in the conversation: the user still sees everything, and the
  model gets only what follows from the last one. It works the same with every provider.
- A provider that fails for a while (`ProviderError::Temporary`) is asked again up to five times by
  `StreamAgentTurnService`, but not a local server. Meanwhile the UI gets an `AgentActivity`.
- A command that `bash` starts in the background goes on until the agent stops it, its run ends or the
  app closes (`BackgroundCommandsAdapter`). It ends with everything it started (`ShellProcess`).
- The pictures a tool gives, `read_file` or an MCP server, are kept as attachments of its result, and
  reach the model like the ones of a prompt.
- `EvaluatePermissionService` decides whether a call runs, asks or is refused.
- A **checkpoint** is a commit under `refs/cyrano/checkpoints/` with every file as it was when a run
  starts and ends. It uses an index of its own, so yours and your files are never touched. Rewind and
  fork are built on them, and outside a git repository they only take the conversation.
- What the models cost is a ledger of its own, `usage_entries`: a row for each call to a model, written by
  `RecordUsageService` with the cost it had that day. It has no foreign keys, so it stays when a session
  is rewound or deleted, and a fork does not copy it. What a subagent uses goes to its parent. The cost
  is the one the provider reports or, if it reports none, comes from the prices of models.dev, asked for
  at most once a day. Without a price it is unknown, never zero. `bundled_prices.json` has the prices to
  use until the first download; to update them before a release, run
  `cargo test -p cyrano-infrastructure update_bundled_prices -- --ignored`.
- The model providers are listed in `ProviderSpec::catalog()`. Their clients are in
  `infrastructure/clients/llm`, a folder for each.

## UI

- `features/`: the screens, by subject. Nothing outside imports from here, except `App.tsx`.
- `components/ui/`: the primitives. `components/`: pieces several features share.
- `app/queries/`: what is read from the backend and changed in it, with TanStack Query.
- `stores/`: the state of the interface, with Zustand.
- `ipc/`: the generated types and calls.

To add something the user can do: write the use case and its command, register both (in
`src-tauri/src/wiring/` and `infrastructure/ipc/specta_builder.rs`), run the Rust tests to generate the
bindings, and call it from `app/queries/`.
