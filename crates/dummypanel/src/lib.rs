use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent, PanelState};
use gpui_kit::base::v_flex;
use gpui_kit::component::dock::Panel;
use gpui_kit::prelude::*;
use gpui_kit::*;
use panel_common::RestorabelPanel;
use project::{Project, ProjectId};
use projects_registry::ProjectsRegistry;
use serde::{Deserialize, Serialize};

pub fn init(cx: &mut App) {
    DummyPanel::register_restorable(cx);
}

pub struct DummyPanel {
    name: SharedString,
    content: SharedString,
    project: Entity<Project>,
    focus: FocusHandle,
}

impl RestorabelPanel for DummyPanel {
    const PANEL_NAME: &'static str = "dummy-panel";
    type State = DummyPanelState;
    fn dump_state(&self, cx: &App) -> Self::State {
        Self::State {
            name: self.name.clone(),
            content: self.content.clone(),
            project_id: self.project.read(cx).id(),
        }
    }
    fn restore(state: Option<Self::State>, cx: &mut App) -> Option<Entity<Self>> {
        let Some(state) = state else { return None };
        if let Some(project) = ProjectsRegistry::get(state.project_id, cx) {
            Some(cx.new(|cx| Self {
                name: state.name,
                content: state.content,
                project,
                focus: cx.focus_handle(),
            }))
        } else {
            None
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct DummyPanelState {
    pub name: SharedString,
    pub content: SharedString,
    pub project_id: ProjectId,
}

impl Focusable for DummyPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for DummyPanel {}

impl BasePanel for DummyPanel {
    fn panel_name(&self) -> &'static str {
        Self::PANEL_NAME
    }
    fn dump(&self, cx: &App) -> PanelState {
        Self::dump_panel(&self, cx)
    }
}

impl Panel for DummyPanel {
    fn title(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.name.clone()
    }
}

impl DummyPanel {
    pub fn new(
        name: impl Into<SharedString>,
        content: impl Into<SharedString>,
        project: Entity<Project>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            name: name.into(),
            content: content.into(),
            project,
            focus: cx.focus_handle(),
        }
    }
}

impl Render for DummyPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let project = self.project.read(cx);
        v_flex()
            .child(self.content.clone())
            .child(format!("{:?}", project.name()))
    }
}
