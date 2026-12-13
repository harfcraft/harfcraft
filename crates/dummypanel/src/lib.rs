mod broken_panel;
use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent, PanelInfo, PanelState, register_panel};
use gpui_kit::base::v_flex;
use gpui_kit::component::dock::{Panel, panel_handle};
use gpui_kit::prelude::*;
use gpui_kit::*;
use project::{Project, ProjectId};
use projects_registry::ProjectsRegistry;
use serde::{Deserialize, Serialize};

use crate::broken_panel::BrokenPanel;

pub const PANEL_NAME: &'static str = "dummy-panel";

pub fn init(cx: &mut App) {
    register_panel(cx, PANEL_NAME, move |content, _, cx| {
        let state = content.state();
        if let Some(panel) = DummyPanel::restore(state, cx) {
            panel_handle(panel)
        } else {
            let dock = content.dock_area().clone();
            cx.defer(move |cx| {
                _ = dock.update_in(cx, |dock, window, cx| {
                    dock.set_locked(true, window, cx);
                });
            });
            panel_handle(cx.new(|cx| BrokenPanel::new(cx)))
        }
    });
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct DummyPanelState {
    pub name: SharedString,
    pub content: SharedString,
    pub project_id: ProjectId,
}

pub struct DummyPanel {
    name: SharedString,
    content: SharedString,
    project: Entity<Project>,
    focus: FocusHandle,
}

impl Focusable for DummyPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for DummyPanel {}

impl BasePanel for DummyPanel {
    fn panel_name(&self) -> &'static str {
        PANEL_NAME
    }
    fn dump(&self, cx: &App) -> PanelState {
        let mut state = PanelState::new(PANEL_NAME);
        if let Ok(value) = serde_json::to_value(DummyPanelState {
            name: self.name.clone(),
            content: self.content.clone(),
            project_id: self.project.read(cx).id(),
        }) {
            state.info = PanelInfo::panel(value);
        }
        state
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
            project: project,
            focus: cx.focus_handle(),
        }
    }
    pub fn restore(state: &PanelState, cx: &mut App) -> Option<Entity<Self>> {
        if let PanelInfo::Panel(value) = &state.info
            && let Ok(state) = serde_json::from_value::<DummyPanelState>(value.to_owned())
            && let Some(project) = ProjectsRegistry::get(state.project_id, cx)
        {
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

impl Render for DummyPanel {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let project = self.project.read(cx);
        v_flex()
            .child(self.content.clone())
            .child(format!("{:?}", project.name()))
    }
}
