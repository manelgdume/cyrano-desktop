use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

/// What every Office XML has in common.
pub(super) struct OfficeXml;

impl OfficeXml {
    /// Text runs (`<w:t>`, `<a:t>`), a line per paragraph and a tab between table cells.
    pub(super) fn paragraphs(xml: &str) -> WorkspaceResult<String> {
        let mut text = String::new();
        let mut in_text = false;
        let mut reader = Reader::from_str(xml);
        loop {
            match reader.read_event().map_err(WorkspaceError::io)? {
                Event::Start(tag) if tag.local_name().as_ref() == "t" => in_text = true,
                Event::End(tag) => match tag.local_name().as_ref() {
                    "t" => in_text = false,
                    "p" => text.push('\n'),
                    "tc" => {
                        // The cell's last paragraph ended its line: the row goes on.
                        if text.ends_with('\n') {
                            text.pop();
                        }
                        text.push('\t');
                    }
                    "tr" => text.push('\n'),
                    _ => {}
                },
                Event::Empty(tag) => match tag.local_name().as_ref() {
                    "tab" => text.push('\t'),
                    "br" => text.push('\n'),
                    _ => {}
                },
                Event::Eof => return Ok(text),
                event if in_text => Self::push_text(&mut text, &event)?,
                _ => {}
            }
        }
    }

    /// Text, CDATA and entities (`&amp;`), which come as events of their own.
    pub(super) fn push_text(text: &mut String, event: &Event<'_>) -> WorkspaceResult<()> {
        match event {
            Event::Text(content) => text.push_str(&content.xml_content(XmlVersion::Implicit1_0)),
            Event::CData(content) => text.push_str(&content.xml_content(XmlVersion::Implicit1_0)),
            Event::GeneralRef(reference) => match reference.resolve_char_ref().map_err(WorkspaceError::io)? {
                Some(character) => text.push(character),
                None => {
                    let name = reference.xml_content(XmlVersion::Implicit1_0);
                    text.push_str(quick_xml::escape::resolve_predefined_entity(&name).unwrap_or_default());
                }
            },
            _ => {}
        }
        Ok(())
    }

    pub(super) fn attribute(tag: &BytesStart<'_>, name: &str) -> WorkspaceResult<Option<String>> {
        let Some(attribute) = tag.try_get_attribute(name).map_err(WorkspaceError::io)? else {
            return Ok(None);
        };
        let value = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(WorkspaceError::io)?;
        Ok(Some(value.into_owned()))
    }
}
