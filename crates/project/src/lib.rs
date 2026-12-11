use norad::{Font, designspace::DesignSpaceDocument};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub enum ProjectSource {
    UnifiedFontObject(Font),
    DesignSpace(DesignSpaceDocument),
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
            Self::load_ufo(path)
        } else {
            Self::load_designspace(path)
        }
    }

    fn load_ufo(path: PathBuf) -> anyhow::Result<Self> {
        let font = Font::load(&path)?;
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
    }
    fn load_designspace(path: PathBuf) -> anyhow::Result<Self> {
        let doc = DesignSpaceDocument::load(&path)?;
        let name = doc
            .sources
            .first()
            .and_then(|s| s.familyname.clone())
            .unwrap_or("Unnamed.designspace".into());
        Ok(Self {
            source: ProjectSource::DesignSpace(doc),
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

    pub fn source(&self) -> &ProjectSource {
        &self.source
    }
}
