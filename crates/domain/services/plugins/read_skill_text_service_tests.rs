use super::*;

fn read(text: &str) -> ReadSkillTextServiceResponse {
    ReadSkillTextService::new().execute(ReadSkillTextServiceRequest { text, folder: "pdf" })
}

#[test]
fn a_skill_has_a_name_when_to_use_it_and_instructions() {
    let skill =
        read("---\nname: pdf-tools\ndescription: Use for PDFs.\nlicense: MIT\n---\n\n# PDF\n\nRun it.\n");

    let expected = ReadSkillTextServiceResponse {
        name: "pdf-tools".into(),
        description: "Use for PDFs.".into(),
        content: "# PDF\n\nRun it.".into(),
    };
    assert_eq!(skill, expected);
}

#[test]
fn a_description_is_read_however_it_is_written() {
    for (written, expected) in [
        ("Use when: a PDF is there", "Use when: a PDF is there"),
        ("\"Any \\\"PDF\\\" file\"", "Any \"PDF\" file"),
        ("'It''s for PDFs'", "It's for PDFs"),
        (
            ">\n  Use for PDFs,\n  also long ones.",
            "Use for PDFs, also long ones.",
        ),
        ("|-\n  Use for PDFs.\n\n  Always.", "Use for PDFs. Always."),
        ("\n  Use for PDFs.", "Use for PDFs."),
    ] {
        let skill = read(&format!(
            "---\nname: pdf\ndescription: {written}\nlicense: MIT\n---\nRun it."
        ));

        assert_eq!(skill.description, expected, "{written}");
    }
}

#[test]
fn what_is_missing_comes_from_the_folder_and_the_instructions() {
    for text in [
        "# PDF\r\n\r\nRun it.\r\nThen stop.",
        "---\ndescription:\n---\n# PDF\n\nRun it.\nThen stop.",
    ] {
        let skill = read(text);

        assert_eq!(
            (skill.name.as_str(), skill.description.as_str()),
            ("pdf", "Run it."),
            "{text}"
        );
        assert!(skill.content.ends_with("Run it.\nThen stop."), "{text}");
    }
}
