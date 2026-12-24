//! Files of a project.

pub mod fs_files_adapter;
mod office_archive;
mod office_sheets;
pub mod office_texts_adapter;
mod office_xml;
mod workspace_folder;

pub use fs_files_adapter::*;
pub use office_texts_adapter::*;
