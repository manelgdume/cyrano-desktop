use super::*;

fn matches(tools: &[&str], pattern: Option<&str>, tool: &str, target: &str) -> bool {
    let tools: Vec<String> = tools.iter().map(|name| name.to_string()).collect();
    MatchHookService::new()
        .execute(MatchHookServiceRequest {
            tools: &tools,
            pattern,
            tool,
            target,
        })
        .matches
}

#[test]
fn a_hook_is_for_the_tools_it_names_or_for_all() {
    for (tools, tool, expected) in [
        (&[][..], "bash", true),
        (&["*"], "bash", true),
        (&[" bash "], "bash", true),
        (&["edit_file", "write_file"], "write_file", true),
        (&["edit_file", "write_file"], "bash", false),
        (&["bash"], "bash_2", false),
        (&["mcp__*"], "mcp__gh__issue", true),
        (&["mcp__*"], "bash", false),
        (&["mcp__*__issue"], "mcp__gh__issue", true),
    ] {
        assert_eq!(matches(tools, None, tool, ""), expected, "{tools:?} on {tool}");
    }
}

#[test]
fn a_hook_is_for_the_commands_or_the_files_of_its_pattern() {
    for (pattern, target, expected) in [
        (" ", "make", true),
        ("git push", "cd api && git push -f", true),
        ("git push", "git pull", false),
        ("*.rs", "src/main.rs", true),
        ("*.rs", "src/main.rs.bak", false),
        ("src/*/tests/*.rs", r"src\api\tests\a.rs", true),
        (r"src\api", "src/api/a.rs", true),
        ("git * --force*", "git push origin --force", true),
        ("git * --force*", "git push", false),
        // The start and the end can't be the same letters.
        ("aba*aba", "aba", false),
        ("*año*", "un año más", true),
    ] {
        assert_eq!(
            matches(&[], Some(pattern), "bash", target),
            expected,
            "{pattern} on {target}"
        );
    }
}

#[test]
fn a_hook_with_tools_and_a_pattern_needs_both() {
    for (tool, target, expected) in [
        ("edit_file", "a.rs", true),
        ("edit_file", "a.ts", false),
        ("bash", "a.rs", false),
    ] {
        let matches = matches(&["edit_file"], Some("*.rs"), tool, target);

        assert_eq!(matches, expected, "{tool} on {target}");
    }
}
