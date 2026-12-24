use super::mcp_client::McpClient;
use super::mcp_wire::{RpcResponse, ServerRequest};
use crate::clients::process::ProcessCommand;
use cyrano_domain::exceptions::PluginResult;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
use tokio::sync::{mpsc, oneshot, Mutex as AsyncMutex};

type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Result<Value, String>>>>>;

/// A server that runs here, one JSON message per line.
pub(super) struct McpStdioConnection {
    stdin: Arc<AsyncMutex<ChildStdin>>,
    pending: Pending,
    next: AtomicU64,
    /// The last lines it wrote to stderr, to explain its failures.
    stderr_tail: Arc<Mutex<Vec<String>>>,
    _child: Child,
}

impl McpStdioConnection {
    pub(super) async fn spawn(
        command: &str,
        args: &[String],
        env: &[(String, String)],
    ) -> PluginResult<Self> {
        let mut child = Self::command(command, args, env)
            .spawn()
            .map_err(|e| McpClient::failure(format!("could not start `{command}`: {e}")))?;
        let stdin = Arc::new(AsyncMutex::new(child.stdin.take().expect("piped")));
        let stdout = child.stdout.take().expect("piped");
        let stderr = child.stderr.take().expect("piped");
        let pending: Pending = Arc::default();
        let stderr_tail: Arc<Mutex<Vec<String>>> = Arc::default();
        // Replies wait in a queue, so writing one never holds up reading.
        let (replies, queued_replies) = mpsc::unbounded_channel();
        tokio::spawn(Self::keep_tail(stderr, stderr_tail.clone()));
        tokio::spawn(Self::read_messages(stdout, pending.clone(), replies));
        tokio::spawn(Self::send_replies(queued_replies, stdin.clone()));
        Ok(Self {
            stdin,
            pending,
            next: AtomicU64::new(1),
            stderr_tail,
            _child: child,
        })
    }

    pub(super) async fn write(&self, message: &Value) -> PluginResult<()> {
        Self::write_line(&self.stdin, message)
            .await
            .map_err(McpClient::failure)
    }

    pub(super) async fn request(
        &self,
        method: &str,
        params: Value,
        timeout: Duration,
    ) -> PluginResult<Value> {
        let id = self.next.fetch_add(1, Ordering::SeqCst);
        let (sender, response) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, sender);
        self.write(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await?;
        match tokio::time::timeout(timeout, response).await {
            Ok(Ok(Ok(result))) => Ok(result),
            Ok(Ok(Err(reason))) => Err(McpClient::failure(self.with_stderr(reason))),
            Ok(Err(_)) => Err(McpClient::failure(self.with_stderr("the server exited".into()))),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                Err(McpClient::failure(format!("`{method}` timed out")))
            }
        }
    }

    fn with_stderr(&self, reason: String) -> String {
        let tail = self.stderr_tail.lock().unwrap();
        match tail.last() {
            Some(last) => format!("{reason} ({last})"),
            None => reason,
        }
    }

    fn command(program: &str, args: &[String], env: &[(String, String)]) -> Command {
        let mut command = if cfg!(windows) {
            // npx, uvx & co. are .cmd shims on Windows.
            let mut shell = ProcessCommand::create("cmd.exe");
            shell.arg("/d").arg("/c").arg(program);
            shell
        } else {
            ProcessCommand::create(program)
        };
        command
            .args(args)
            .envs(env.iter().map(|(name, value)| (name.as_str(), value.as_str())))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    /// Sends one JSON-RPC message on a line of its own.
    async fn write_line(stdin: &AsyncMutex<ChildStdin>, message: &Value) -> std::io::Result<()> {
        let mut line = message.to_string();
        line.push('\n');
        let mut stdin = stdin.lock().await;
        stdin.write_all(line.as_bytes()).await?;
        stdin.flush().await
    }

    /// Keeps the last lines the server writes to stderr, to explain its failures.
    async fn keep_tail(stderr: ChildStderr, tail: Arc<Mutex<Vec<String>>>) {
        let mut lines = BufReader::new(stderr).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let mut tail = tail.lock().unwrap();
            tail.push(line);
            if tail.len() > 20 {
                tail.remove(0);
            }
        }
    }

    /// Hands each response to the request waiting for it, and queues an answer to each request
    /// of the server's own, until the server closes its output.
    async fn read_messages(stdout: ChildStdout, pending: Pending, replies: mpsc::UnboundedSender<Value>) {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let Ok(message) = serde_json::from_str::<Value>(&line) else {
                continue;
            };
            let is_response = message.get("result").is_some() || message.get("error").is_some();
            match (message.get("id"), message.get("method")) {
                (Some(id), None) if is_response => {
                    let waiting = id.as_u64().and_then(|id| pending.lock().unwrap().remove(&id));
                    if let Some(waiting) = waiting {
                        let _ = waiting.send(RpcResponse::outcome(&message));
                    }
                }
                (Some(id), Some(method)) => {
                    let _ = replies.send(ServerRequest::answer(id, method));
                }
                _ => {} // notifications
            }
        }
        // Server gone: fail everything still waiting.
        for (_, waiting) in pending.lock().unwrap().drain() {
            let _ = waiting.send(Err("the server exited".into()));
        }
    }

    /// Sends the replies to the server's own requests (ping, roots/list).
    async fn send_replies(mut replies: mpsc::UnboundedReceiver<Value>, stdin: Arc<AsyncMutex<ChildStdin>>) {
        while let Some(reply) = replies.recv().await {
            if Self::write_line(&stdin, &reply).await.is_err() {
                break;
            }
        }
    }
}
