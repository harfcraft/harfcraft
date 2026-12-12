use norad::Font;
use std::path::{Path, PathBuf};

pub enum ProjectKind {
    UnifiedFontObject(Font),
}

pub struct Project {
    kind: ProjectKind,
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
            kind: ProjectKind::UnifiedFontObject(font),
            path,
            name,
        })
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
