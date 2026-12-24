use super::office_xml::OfficeXml;
use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

/// What the parts of a workbook say.
pub(super) struct OfficeSheets;

impl OfficeSheets {
    pub(super) fn sheet_names(xml: &str) -> WorkspaceResult<Vec<String>> {
        let mut names = Vec::new();
        let mut reader = Reader::from_str(xml);
        loop {
            match reader.read_event().map_err(WorkspaceError::io)? {
                Event::Start(tag) | Event::Empty(tag) if tag.local_name().as_ref() == "sheet" => {
                    names.extend(OfficeXml::attribute(&tag, "name")?);
                }
                Event::Eof => return Ok(names),
                _ => {}
            }
        }
    }

    pub(super) fn shared_strings(xml: &str) -> WorkspaceResult<Vec<String>> {
        let mut strings = Vec::new();
        let mut current = String::new();
        let mut in_text = false;
        let mut reader = Reader::from_str(xml);
        loop {
            match reader.read_event().map_err(WorkspaceError::io)? {
                Event::Start(tag) if tag.local_name().as_ref() == "t" => in_text = true,
                Event::End(tag) => match tag.local_name().as_ref() {
                    "t" => in_text = false,
                    "si" => strings.push(std::mem::take(&mut current)),
                    _ => {}
                },
                Event::Eof => return Ok(strings),
                event if in_text => OfficeXml::push_text(&mut current, &event)?,
                _ => {}
            }
        }
    }

    pub(super) fn rows(xml: &str, shared: &[String]) -> WorkspaceResult<String> {
        let mut rows = SheetRows::new(shared);
        let mut reader = Reader::from_str(xml);
        loop {
            match reader.read_event().map_err(WorkspaceError::io)? {
                Event::Start(tag) => rows.start(&tag)?,
                Event::End(tag) => rows.end(tag.local_name().as_ref()),
                Event::Eof => return Ok(rows.text),
                event if rows.in_value => OfficeXml::push_text(&mut rows.value, &event)?,
                _ => {}
            }
        }
    }
}

/// The rows of a sheet while its XML is read.
struct SheetRows<'a> {
    /// The workbook's texts, which cells name by position.
    shared: &'a [String],
    /// The finished rows.
    text: String,
    row: Vec<String>,
    /// The current cell: its column, and what it holds.
    column: usize,
    value: String,
    is_shared: bool,
    in_value: bool,
}

impl<'a> SheetRows<'a> {
    fn new(shared: &'a [String]) -> Self {
        Self {
            shared,
            text: String::new(),
            row: Vec::new(),
            column: 0,
            value: String::new(),
            is_shared: false,
            in_value: false,
        }
    }

    fn start(&mut self, element: &BytesStart<'_>) -> WorkspaceResult<()> {
        match element.local_name().as_ref() {
            "row" => self.row.clear(),
            "c" => {
                self.value.clear();
                self.is_shared = OfficeXml::attribute(element, "t")?.as_deref() == Some("s");
                self.column = OfficeXml::attribute(element, "r")?
                    .map_or(self.row.len(), |reference| Self::column(&reference));
            }
            // A value, or text written in the cell itself.
            "v" | "t" => self.in_value = true,
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, element: &str) {
        match element {
            "v" | "t" => self.in_value = false,
            "c" => {
                // Empty cells are left out of the file.
                while self.row.len() < self.column {
                    self.row.push(String::new());
                }
                self.row.push(self.cell());
            }
            "row" => {
                self.text.push_str(&self.row.join("\t"));
                self.text.push('\n');
            }
            _ => {}
        }
    }

    fn cell(&self) -> String {
        if !self.is_shared {
            return self.value.clone();
        }
        self.value
            .parse::<usize>()
            .ok()
            .and_then(|position| self.shared.get(position))
            .cloned()
            .unwrap_or_default()
    }

    /// `C7` → 2. Sheets end at column XFD (16,384).
    fn column(reference: &str) -> usize {
        reference
            .bytes()
            .take_while(u8::is_ascii_uppercase)
            .take(3)
            .fold(0, |n, b| n * 26 + usize::from(b - b'A') + 1)
            .saturating_sub(1)
    }
}
