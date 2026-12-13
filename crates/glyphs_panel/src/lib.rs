use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::dock::Panel;
use gpui_kit::*;
use panel_common::RestorabelPanel;
use project::{Project, ProjectId};
use projects_registry::ProjectsRegistry;
use serde::{Deserialize, Serialize};

pub fn init(cx: &mut App) {
    GlyphsPanel::register_restorable(cx);
}

pub struct GlyphsPanel {
    project: Entity<Project>,
    focus: FocusHandle,
}

#[derive(Deserialize, Serialize)]
pub struct GlyphsPanelState {
    project_id: ProjectId,
}

impl GlyphsPanel {
    pub fn new(project: Entity<Project>, cx: &mut Context<Self>) -> Self {
        Self {
            project,
            focus: cx.focus_handle(),
        }
    }
}

impl RestorabelPanel for GlyphsPanel {
    const PANEL_NAME: &'static str = "glyphs-panel";
    type State = GlyphsPanelState;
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

impl Focusable for GlyphsPanel {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for GlyphsPanel {}

impl BasePanel for GlyphsPanel {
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

impl Panel for GlyphsPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        "Glyphs"
    }
}

impl Render for GlyphsPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .track_focus(&self.focus)
            .child(self.project.read(cx).name().to_owned())
    }
}
