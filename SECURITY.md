# Security

## Report a vulnerability

Please don't open a public issue. Use **Report a vulnerability** in the Security tab of the
repository on GitHub, and say how to reproduce it. Only the latest version gets fixes.

## What protects you, and what does not

Cyrano lets a language model read files, change them and run commands on your computer. A model can
be wrong, and can be misled by what it reads: a file, a web page, the answer of a tool.

**What the app does**

- An agent asks before it edits a file, runs a command or calls a plugin tool, unless you always
  allowed it. Reading, listing and searching never ask.
- "Always allow" on a command covers that command with more arguments, and never another one chained
  to it (`&&`, `;`, `|`, `$(…)`…).
- In ask and plan modes no file tool can change anything, and commands need your approval or a rule,
  even with "Never ask".
- The file tools can't leave the folder of the session, symbolic links included.
- API keys and plugin secrets are kept in the keychain of the system, never in the database.

**What it does not do**

- **There is no sandbox.** A command you approve runs with your own permissions: it can read and
  change anything you can, also outside the project, and use the network.
- **"Never ask" approves everything** in agent mode. Use it where nothing can be lost, such as a
  virtual machine.
- **MCP servers and hooks are programs of others**, and run with your permissions. Install only those
  you trust.
- **A worktree separates changes, not access.** It does not keep an agent away from the rest of the
  disk.
- What an agent reads is sent to the provider of its model.

The log can hold paths, commands and server addresses. Look through it before you share it.
