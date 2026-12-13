use gpui_kit::{App, Entity, Global};
use project::{Project, ProjectId};
use rustc_hash::FxHashMap;

#[derive(Default)]
pub struct ProjectsRegistry(FxHashMap<ProjectId, Entity<Project>>);

impl Global for ProjectsRegistry {}

impl ProjectsRegistry {
    fn global(cx: &App) -> &Self {
        cx.global()
    }
    fn global_mut(cx: &mut App) -> &mut Self {
        cx.global_mut()
    }

    pub fn get(id: ProjectId, cx: &App) -> Option<Entity<Project>> {
        Self::global(cx).0.get(&id).map(Clone::clone)
    }
    pub fn set(id: ProjectId, project: Entity<Project>, cx: &mut App) {
        Self::global_mut(cx).0.insert(id, project);
    }
    pub fn remove(id: ProjectId, cx: &mut App) {
        Self::global_mut(cx).0.remove(&id);
    }
}

pub fn init(cx: &mut App) {
    cx.set_global(ProjectsRegistry::default());
}
