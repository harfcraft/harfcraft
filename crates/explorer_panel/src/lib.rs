use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::dock::Panel;
use gpui_kit::*;
use project::Project;

const PANEL_NAME: &'static str = "explorer-panel";

pub struct ExplorerPanel {
    project: Entity<Project>,
    focus: FocusHandle,
}

impl ExplorerPanel {
    pub fn new(project: Entity<Project>, cx: &mut Context<Self>) -> Self {
        Self {
            project,
            focus: cx.focus_handle(),
        }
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
        PANEL_NAME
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
