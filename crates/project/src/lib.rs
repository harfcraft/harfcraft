use norad::Font;
use std::path::{Path, PathBuf};

pub struct Project {
    font: Font,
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
        Ok(Self { font, path, name })
    }

    pub fn font(&self) -> &Font {
        &self.font
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}
