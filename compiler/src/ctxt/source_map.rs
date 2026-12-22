use std::sync::Arc;

use miette::NamedSource;

/// Defines file to compile id
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FileId(u32);
impl nohash_hasher::IsEnabled for FileId {}

/// Maps [`FileId`] to a [`NamedSource<String>`]
pub struct SourceMap {
    map: Vec<Arc<NamedSource<String>>>,
}

impl SourceMap {
    pub fn new() -> Self {
        Self { map: Vec::new() }
    }

    pub fn insert(&mut self, name: String, text: String) -> FileId {
        let source = Arc::new(NamedSource::new(name, text));
        self.map.push(source);
        FileId(self.map.len() as u32 - 1)
    }

    pub fn get(&self, id: FileId) -> &Arc<NamedSource<String>> {
        &self.map[id.0 as usize]
    }
}

impl Default for SourceMap {
    fn default() -> Self {
        Self::new()
    }
}
