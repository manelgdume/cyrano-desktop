use super::*;
use tempfile::TempDir;

/// A folder with these files, which has a skill called as `name` at its root if it has any.
fn folder(files: &[(&str, &str)]) -> (TempDir, SkillFolders) {
    let folder = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let file = folder.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let folders = SkillFolders::new(folder.path().into(), "my-skills");
    (folder, folders)
}

fn paths(skills: &[SkillPackage]) -> Vec<&str> {
    skills.iter().map(|skill| skill.path.as_str()).collect()
}

#[test]
fn a_skill_comes_with_what_is_in_its_folder() {
    let (_folder, folders) = folder(&[
        ("skills/pdf/SKILL.md", "---\ndescription: For PDFs\n---\nRun it."),
        ("skills/pdf/scripts/run.py", "print()"),
        ("skills/pdf/forms.md", "Fill them."),
        ("skills/pdf/node_modules/x/index.js", "x"),
        ("README.md", "# Skills"),
    ]);

    let skills = folders.find("").unwrap();

    let file = |path: &str, text: &str| SkillFile {
        path: path.into(),
        bytes: text.into(),
    };
    let expected = SkillPackage {
        path: "skills/pdf".into(),
        name: "pdf".into(),
        description: "For PDFs".into(),
        content: "Run it.".into(),
        files: vec![file("forms.md", "Fill them."), file("scripts/run.py", "print()")],
    };
    assert_eq!(skills, [expected]);
}

#[test]
fn skills_are_looked_for_in_every_folder_or_only_in_one() {
    let (_folder, folders) = folder(&[
        ("b/SKILL.md", "B."),
        ("a/deep/one/SKILL.md", "One."),
        ("a/deep/one/examples/SKILL.md", "Not another skill."),
        ("node_modules/x/SKILL.md", "X."),
        ("1/2/3/4/5/6/7/SKILL.md", "Too deep."),
    ]);

    let all = folders.find("").unwrap();
    let some = folders.find("a/deep").unwrap();

    assert_eq!(paths(&all), ["a/deep/one", "b"]);
    assert_eq!(paths(&some), ["a/deep/one"]);
}

#[test]
fn a_folder_can_be_a_skill_itself() {
    let (_folder, folders) = folder(&[("SKILL.md", "Run it."), ("notes/SKILL.md", "More.")]);

    let skills = folders.find("").unwrap();

    let skill = &skills[0];
    assert_eq!((skill.path.as_str(), skill.name.as_str()), ("", "my-skills"));
    assert_eq!(skill.files[0].path, "notes/SKILL.md");
}

#[test]
fn a_skill_that_is_too_large_is_left_out_and_an_error_when_it_is_the_only_one() {
    let many: Vec<_> = (0..=SkillFolders::MAX_FILES)
        .map(|number| format!("large/{number}.txt"))
        .collect();
    let mut files: Vec<_> = many.iter().map(|path| (path.as_str(), "")).collect();
    files.extend([("large/SKILL.md", "Large."), ("small/SKILL.md", "Small.")]);
    let (_folder, folders) = folder(&files);

    let all = folders.find("").unwrap();
    let error = folders.find("large").unwrap_err();

    assert_eq!(paths(&all), ["small"]);
    assert!(error.to_string().contains("too large"), "{error}");
}

#[test]
fn without_skills_it_says_so() {
    let (_folder, folders) = folder(&[("docs/README.md", "Nothing.")]);

    for (path, reason) in [("", "no skills there"), ("skills", "no folder skills")] {
        let error = folders.find(path).unwrap_err().to_string();

        assert!(error.contains(reason), "{path}: {error}");
    }
}
