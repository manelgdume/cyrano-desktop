//! Keeps tool paths inside the workspace root. Pure string logic: the adapter also checks
//! symlinks on disk.

use crate::exceptions::WorkspaceError;
use crate::request::ResolvePathServiceRequest;
use crate::response::ResolvePathServiceResponse;

#[derive(Debug, Default, Clone, Copy)]
pub struct ResolvePathService;

impl ResolvePathService {
    pub fn new() -> Self {
        Self
    }

    /// Absolute path (with `/` separators) of `path` inside `root`; an error when it leaves
    /// `root`.
    pub fn execute(
        &self,
        input: ResolvePathServiceRequest<'_>,
    ) -> Result<ResolvePathServiceResponse, WorkspaceError> {
        let ResolvePathServiceRequest { root, path } = input;
        let outside = || WorkspaceError::InvalidValue {
            field: "path",
            reason: format!("`{path}` is outside the workspace"),
        };
        let root_parts = Self::components(root).ok_or_else(outside)?;
        let parts = Self::components(&Self::join_to_root(root, path)).ok_or_else(outside)?;
        if !Self::is_within(&parts, &root_parts, Self::is_windows_root(root)) {
            return Err(outside());
        }
        Ok(ResolvePathServiceResponse {
            path: Self::rebuild(root, &root_parts, &parts[root_parts.len()..]),
        })
    }

    /// An absolute path as it is; a relative one under `root`.
    fn join_to_root(root: &str, path: &str) -> String {
        if Self::is_absolute(path) {
            path.to_string()
        } else {
            format!("{root}/{path}")
        }
    }

    /// Whether `parts` starts with every component of the root (case-insensitive on Windows).
    fn is_within(parts: &[String], root_parts: &[String], windows: bool) -> bool {
        parts.len() >= root_parts.len()
            && root_parts
                .iter()
                .zip(parts)
                .all(|(root_part, part)| Self::same(root_part, part, windows))
    }

    /// The root as written (so callers can compare prefixes), then the rest with `/`.
    fn rebuild(root: &str, root_parts: &[String], rest: &[String]) -> String {
        let lead = if root.starts_with('/') { "/" } else { "" };
        format!("{lead}{}", [root_parts, rest].concat().join("/"))
    }

    fn is_windows_root(root: &str) -> bool {
        root.len() >= 2 && root.as_bytes()[1] == b':'
    }

    fn is_absolute(path: &str) -> bool {
        path.starts_with('/') || path.starts_with('\\') || (path.len() >= 2 && path.as_bytes()[1] == b':')
    }

    /// Splits into normalized components, resolving `.` and `..`. `None` if `..` climbs past
    /// the start.
    fn components(path: &str) -> Option<Vec<String>> {
        let mut parts: Vec<String> = Vec::new();
        for part in path.split(['/', '\\']) {
            match part {
                "" | "." => {}
                ".." => {
                    parts.pop()?;
                }
                name => parts.push(name.to_string()),
            }
        }
        Some(parts)
    }

    fn same(left: &str, right: &str, windows: bool) -> bool {
        if windows {
            left.eq_ignore_ascii_case(right)
        } else {
            left == right
        }
    }
}

#[cfg(test)]
#[path = "resolve_path_service_tests.rs"]
mod tests;
