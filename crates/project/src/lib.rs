use anyhow::anyhow;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub enum ProjectSource {
    UnifiedFontObject(norad::Font),
    DesignSpace(norad::designspace::DesignSpaceDocument),
}

pub struct Project {
    source: ProjectSource,
    path: PathBuf,
    name: String,
}

impl Project {
    pub fn from_path(path: &Path) -> anyhow::Result<Self> {
        let path = path.canonicalize()?;
        let metadata = fs::metadata(&path)?;
        if metadata.is_dir() {
            let font = norad::Font::load(&path)?;
            let name = font
                .font_info
                .family_name
                .clone()
                .unwrap_or("Unnamed.ufo".into());
            Ok(Self {
                source: ProjectSource::UnifiedFontObject(font),
                path,
                name,
            })
        } else {
            Err(anyhow!("DesignSpace are not yet supported"))
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn source(&self) -> &ProjectSource {
        &self.source
    }
}
