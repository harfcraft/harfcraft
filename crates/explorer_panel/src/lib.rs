use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::dock::Panel;
use gpui_kit::*;
use panel_common::RestorabelPanel;
use project::{Project, ProjectId};
use projects_registry::ProjectsRegistry;
use serde::{Deserialize, Serialize};

pub fn init(cx: &mut App) {
    ExplorerPanel::register_restorable(cx);
}

pub struct ExplorerPanel {
    project: Entity<Project>,
    focus: FocusHandle,
}

#[derive(Deserialize, Serialize)]
pub struct ExplorerPanelState {
    project_id: ProjectId,
}

impl ExplorerPanel {
    pub fn new(project: Entity<Project>, cx: &mut Context<Self>) -> Self {
        Self {
            project,
            focus: cx.focus_handle(),
        }
    }
}

impl RestorabelPanel for ExplorerPanel {
    const PANEL_NAME: &'static str = "explorer-panel";
    type State = ExplorerPanelState;
    fn dump_state(&self, cx: &App) -> Self::State {
        Self::State {
            project_id: self.project.read(cx).id(),
        }
    }

    fn restore(state: Option<Self::State>, cx: &mut App) -> Option<Entity<Self>> {
        let Some(state) = state else {
            return None;
        };
        let Some(project) = ProjectsRegistry::get(state.project_id, cx) else {
            return None;
        };
        Some(cx.new(|cx| Self::new(project, cx)))
    }
}

impl Focusable for ExplorerPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for ExplorerPanel {}

impl BasePanel for ExplorerPanel {
    fn panel_name(&self) -> &'static str {
        Self::PANEL_NAME
    }
    fn closable(&self, _: &App) -> bool {
        false
    }
    fn zoomable(&self, _: &App) -> bool {
        false
    }
}

impl Panel for ExplorerPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Explorer"
    }
}

impl Render for ExplorerPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .child(self.project.read(cx).name().to_owned())
    }
}
