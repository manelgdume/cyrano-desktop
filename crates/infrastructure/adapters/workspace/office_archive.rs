use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use std::io::{Cursor, Read};
use zip::ZipArchive;

/// An Office file: a zip of XML, one part per document, sheet or slide.
pub(super) struct OfficeArchive<'a> {
    zip: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> OfficeArchive<'a> {
    /// The most one part may take unpacked, against files made to blow up.
    const MAX_PART: u64 = 64 * 1024 * 1024;

    pub(super) fn open(data: &'a [u8]) -> WorkspaceResult<Self> {
        let zip = ZipArchive::new(Cursor::new(data)).map_err(WorkspaceError::io)?;
        Ok(Self { zip })
    }

    /// The XML of a part.
    pub(super) fn part(&mut self, name: &str) -> WorkspaceResult<String> {
        let file = self.zip.by_name(name).map_err(WorkspaceError::io)?;
        let mut xml = String::new();
        file.take(Self::MAX_PART)
            .read_to_string(&mut xml)
            .map_err(WorkspaceError::io)?;
        Ok(xml)
    }

    /// The parts named `<prefix><n>.xml`, by number.
    pub(super) fn numbered_parts(&self, prefix: &str) -> Vec<String> {
        let mut found: Vec<(u32, String)> = self
            .zip
            .file_names()
            .filter_map(|name| {
                let name = name.ok()?;
                let number = name.strip_prefix(prefix)?.strip_suffix(".xml")?.parse().ok()?;
                Some((number, name.to_string()))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(_, name)| name).collect()
    }
}
