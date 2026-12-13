use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::dock::Panel;
use gpui_kit::*;
use project::Project;

const PANEL_NAME: &'static str = "glyphs-panel";

pub struct GlyphsPanel {
    project: Entity<Project>,
    focus: FocusHandle,
}

impl GlyphsPanel {
    pub fn new(project: Entity<Project>, cx: &mut Context<Self>) -> Self {
        Self {
            project,
            focus: cx.focus_handle(),
        }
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
        PANEL_NAME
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
