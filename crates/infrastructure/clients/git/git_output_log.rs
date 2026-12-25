//! The commands the app ran, for the user to look at.

use super::UrlCredentials;
use crate::clients::process::CommandOutput;
use cyrano_domain::entities::GitRecord;
use std::collections::VecDeque;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;
use time::OffsetDateTime;

/// The latest commands worth showing, in memory only.
#[derive(Default)]
pub(super) struct GitOutputLog {
    records: Mutex<VecDeque<GitRecord>>,
}

impl GitOutputLog {
    /// Commands kept.
    const MAX: usize = 300;
    /// Characters kept of what a command said.
    const MAX_OUTPUT: usize = 4000;

    pub(super) fn record(&self, dir: &str, args: &[&str], output: &CommandOutput, took: Duration) {
        if Self::reads_only(args) {
            return;
        }
        let said = [
            String::from_utf8_lossy(&output.stdout).trim(),
            output.stderr.as_str(),
        ]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
        let mut records = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        if records.len() == Self::MAX {
            records.pop_front();
        }
        records.push_back(GitRecord {
            time: OffsetDateTime::now_utc(),
            dir: dir.to_string(),
            command: UrlCredentials::mask(&Self::command_line(args)),
            ok: output.ok,
            duration_ms: took.as_millis() as u64,
            output: UrlCredentials::mask(&said)
                .chars()
                .take(Self::MAX_OUTPUT)
                .collect(),
        });
    }

    pub(super) fn list(&self) -> Vec<GitRecord> {
        let records = self.records.lock().unwrap_or_else(PoisonError::into_inner);
        records.iter().cloned().collect()
    }

    /// The app asks git for its state all the time: showing that would bury what changed something.
    fn reads_only(args: &[&str]) -> bool {
        let mut words = args.iter().copied();
        let mut command = words.next();
        while command == Some("-c") {
            words.next(); // its value
            command = words.next();
        }
        let subcommand = words.next();
        match command {
            Some(
                "status" | "diff" | "show" | "log" | "ls-tree" | "rev-parse" | "for-each-ref"
                | "symbolic-ref" | "config" | "update-ref",
            )
            | None => true,
            Some("remote") => subcommand.is_none(),
            Some("stash" | "worktree") => matches!(subcommand, Some("list" | "show")),
            Some(_) => false,
        }
    }

    fn command_line(args: &[&str]) -> String {
        let mut line = String::from("git");
        for argument in args {
            line.push(' ');
            if argument.is_empty() || argument.contains(char::is_whitespace) {
                line.push_str(&format!("\"{}\"", argument.replace('"', "\\\"")));
            } else {
                line.push_str(argument);
            }
        }
        line
    }
}

#[cfg(test)]
#[path = "git_output_log_tests.rs"]
mod tests;
