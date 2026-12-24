use super::*;

fn repository(url: &str, branch: Option<&str>, path: &str) -> SkillSource {
    SkillSource::Repository {
        url: url.into(),
        branch: branch.map(Into::into),
        path: path.into(),
    }
}

#[test]
fn a_repository_is_read_as_people_write_it() {
    let skills = "https://github.com/acme/skills";
    for (text, expected) in [
        ("acme/skills", repository(skills, None, "")),
        (" https://github.com/acme/skills/ ", repository(skills, None, "")),
        ("github.com/acme/skills.git", repository(skills, None, "")),
        ("acme/skills/skills/pdf", repository(skills, None, "skills/pdf")),
        (
            "https://github.com/acme/skills/tree/main/skills/pdf",
            repository(skills, Some("main"), "skills/pdf"),
        ),
        (
            "https://github.com/acme/skills/blob/main/pdf/SKILL.md",
            repository(skills, Some("main"), "pdf"),
        ),
        (
            "https://gitlab.com/acme/skills.git",
            repository("https://gitlab.com/acme/skills.git", None, ""),
        ),
        (
            "git@github.com:acme/skills.git",
            repository("git@github.com:acme/skills.git", None, ""),
        ),
    ] {
        assert_eq!(SkillSource::parse(text), Ok(expected), "{text}");
    }
}

#[test]
fn a_folder_is_read_by_its_whole_path() {
    let (text, folder) = if cfg!(windows) {
        (r"C:\Users\me\skills\", "C:/Users/me/skills")
    } else {
        ("/home/me/skills/", "/home/me/skills")
    };

    assert_eq!(SkillSource::parse(text), Ok(SkillSource::Folder(folder.into())));
}

/// Git would take some of them for an option.
#[test]
fn anything_else_is_refused() {
    for text in [
        "",
        "skills",
        "./skills",
        "../other/skills",
        "--upload-pack=x/y",
        "acme/skills/../../x",
        "acme/skills/tree/--x",
        "http://example.com/skills",
        "ext::sh -c x/y",
    ] {
        assert!(SkillSource::parse(text).is_err(), "{text}");
    }
}

/// So bringing it again replaces it, and its id says where to look for a new version.
#[test]
fn a_skill_is_the_same_however_its_repository_was_given() {
    let repository = "https://github.com/acme/skills";
    for (text, id) in [
        ("acme/skills", format!("{repository}#pdf")),
        (
            "https://github.com/acme/skills/tree/main/pdf",
            format!("{repository}#pdf"),
        ),
        (
            "https://github.com/acme/skills/tree/next/pdf",
            format!("{repository}/tree/next#pdf"),
        ),
    ] {
        let source = SkillSource::parse(text).unwrap();

        assert_eq!(source.id_of("pdf"), id, "{text}");
        assert_eq!(
            SkillSource::parse(&source.to_string()).unwrap().id_of("pdf"),
            id,
            "{text}"
        );
    }
}
