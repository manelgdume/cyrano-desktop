-- The whole schema.

CREATE TABLE projects (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    root_path   TEXT NOT NULL UNIQUE,
    created_at  INTEGER NOT NULL            -- unix milliseconds
);

CREATE TABLE sessions (
    id               TEXT PRIMARY KEY NOT NULL,
    project_id       TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    parent_id        TEXT REFERENCES sessions(id) ON DELETE CASCADE,    -- only in subagents
    parent_call_id   TEXT REFERENCES tool_calls(id) ON DELETE CASCADE,  -- the same as its id
    title            TEXT NOT NULL,
    branch           TEXT,
    base_branch      TEXT,                   -- its worktree starts from it; NULL: the project's HEAD
    worktree_path    TEXT,
    archived         INTEGER NOT NULL DEFAULT 0 CHECK (archived IN (0, 1)),
    created_at       INTEGER NOT NULL,
    updated_at       INTEGER NOT NULL,
    model_provider   TEXT,
    model_id         TEXT,
    effort           TEXT,                   -- NULL: settings default
    fast             INTEGER NOT NULL DEFAULT 0,
    compact_at       INTEGER,                -- input tokens; NULL keeps the whole context
    agent_mode       TEXT NOT NULL DEFAULT 'agent'
);
CREATE INDEX sessions_active ON sessions (archived, created_at);
CREATE INDEX sessions_project ON sessions (project_id);
CREATE INDEX sessions_parent ON sessions (parent_id);
CREATE INDEX sessions_parent_call ON sessions (parent_call_id);

CREATE TABLE terminals (
    id          TEXT PRIMARY KEY NOT NULL,
    project_id  TEXT NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    branch      TEXT,
    cwd         TEXT NOT NULL,
    created_at  INTEGER NOT NULL
);
CREATE INDEX terminals_project ON terminals(project_id, created_at);

-- Key/value store; the app settings live under key 'app' as JSON.
CREATE TABLE settings (
    key    TEXT PRIMARY KEY NOT NULL,
    value  TEXT NOT NULL
);

CREATE TABLE messages (
    seq            INTEGER PRIMARY KEY AUTOINCREMENT,
    id             TEXT NOT NULL UNIQUE,
    session_id     TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    role           TEXT NOT NULL CHECK (role IN ('user', 'assistant')),
    blocks         TEXT NOT NULL,          -- JSON array of blocks
    text           TEXT NOT NULL,          -- plain text, for search
    model          TEXT,                   -- provider/model
    usage          TEXT,                   -- JSON
    provider_state TEXT,                   -- JSON {provider, data}
    created_at     INTEGER NOT NULL
);
CREATE INDEX messages_session ON messages(session_id, seq);

-- What an agent did, or is doing, with each prompt.
CREATE TABLE agent_runs (
    seq             INTEGER PRIMARY KEY AUTOINCREMENT,
    id              TEXT NOT NULL UNIQUE,
    session_id      TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    prompt_id       TEXT NOT NULL REFERENCES messages(id) ON DELETE CASCADE,
    state           TEXT NOT NULL,          -- queued, running, needs_permission or how it ended
    detail          TEXT,                   -- why it failed or was declined
    context_tokens  INTEGER NOT NULL DEFAULT 0,
    created_at      INTEGER NOT NULL,
    started_at      INTEGER,
    updated_at      INTEGER NOT NULL
);
CREATE INDEX agent_runs_session ON agent_runs(session_id, seq);
CREATE INDEX agent_runs_prompt ON agent_runs(prompt_id);
-- A session has at most one run that has not ended.
CREATE UNIQUE INDEX agent_runs_active ON agent_runs(session_id)
    WHERE state IN ('queued', 'running', 'needs_permission');

-- Each tool call is deleted with the run that made it.
CREATE TABLE tool_calls (
    id          TEXT PRIMARY KEY,
    session_id  TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
    run_id      TEXT NOT NULL REFERENCES agent_runs(id) ON DELETE CASCADE,
    tool_use_id TEXT NOT NULL,
    name        TEXT NOT NULL,
    kind        TEXT NOT NULL,
    input       TEXT NOT NULL,
    output      TEXT,
    status      TEXT NOT NULL,
    meta        TEXT NOT NULL,
    started_at  INTEGER NOT NULL,
    finished_at INTEGER
);
CREATE INDEX tool_calls_session ON tool_calls(session_id, started_at);
CREATE INDEX tool_calls_run ON tool_calls(run_id, started_at);

-- The usage ledger: each call to a model, with its cost as it was then. The session is not a
-- reference, because what it spent stays when it is deleted.
CREATE TABLE usage_entries (
    id                  TEXT PRIMARY KEY NOT NULL,
    created_at          INTEGER NOT NULL,
    session_id          TEXT NOT NULL,          -- the parent, for a subagent
    provider            TEXT NOT NULL,
    model_id            TEXT NOT NULL,
    input_tokens        INTEGER NOT NULL,       -- without the cached ones
    output_tokens       INTEGER NOT NULL,
    cache_read_tokens   INTEGER NOT NULL,
    cache_write_tokens  INTEGER NOT NULL,
    charge              TEXT NOT NULL CHECK (charge IN ('priced', 'free', 'unpriced', 'unmeasured')),
    cost                INTEGER,                -- picodollars; only in priced ones
    CHECK ((charge = 'priced') = (cost IS NOT NULL))
);
CREATE INDEX usage_entries_created ON usage_entries(created_at);

-- What the models cost: the last list, in its only row.
CREATE TABLE price_list (
    id          INTEGER PRIMARY KEY CHECK (id = 1),
    checked_at  INTEGER NOT NULL,       -- when newer prices were last looked for
    prices      TEXT NOT NULL           -- JSON array of ModelPrice
);

-- The "always allow" allowlist, the same in every project.
CREATE TABLE permission_rules (
    id         TEXT PRIMARY KEY,
    tool       TEXT NOT NULL,
    pattern    TEXT,
    created_at INTEGER NOT NULL
);

CREATE TABLE plugins (
    id          TEXT PRIMARY KEY NOT NULL,
    name        TEXT NOT NULL,
    description TEXT NOT NULL,
    spec        TEXT NOT NULL,          -- JSON PluginSpec
    enabled     INTEGER NOT NULL CHECK (enabled IN (0, 1)),
    source      TEXT,
    created_at  INTEGER NOT NULL
);
