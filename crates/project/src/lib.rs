use norad::Font;
use serde::{Deserialize, Serialize};
use std::{
    hash::BuildHasher,
    path::{Path, PathBuf},
};

pub enum ProjectKind {
    UnifiedFontObject(Font),
}

#[derive(Default, Hash, PartialEq, Eq, Clone, Copy, Serialize, Deserialize)]
pub struct ProjectId(u64);

impl From<u64> for ProjectId {
    fn from(id: u64) -> Self {
        ProjectId(id)
    }
}

impl Into<u64> for ProjectId {
    fn into(self) -> u64 {
        self.0
    }
}

pub struct Project {
    kind: ProjectKind,
    id: ProjectId,
    path: PathBuf,
    name: String,
}

impl Project {
    pub fn from_path(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let font = Font::load(&path)?;
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Unnamed.ufo")
            .to_string();
        Ok(Self {
            id: rustc_hash::FxBuildHasher.hash_one(&path).into(),
            kind: ProjectKind::UnifiedFontObject(font),
            path,
            name,
        })
    }

    pub fn id(&self) -> ProjectId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn kind(&self) -> &ProjectKind {
        &self.kind
    }

    pub fn glyph_names(&self) -> Vec<String> {
        match &self.kind {
            ProjectKind::UnifiedFontObject(font) => {
                font.iter_names().map(|n| n.to_string()).collect()
            }
        }
    }

    pub fn glyph(&self, name: &str) -> Option<&norad::Glyph> {
        match &self.kind {
            ProjectKind::UnifiedFontObject(font) => font.get_glyph(name),
        }
    }
}
