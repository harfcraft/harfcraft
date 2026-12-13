use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::component::dock::Panel;
use gpui_kit::prelude::*;
use gpui_kit::*;

pub struct BrokenPanel {
    focus: FocusHandle,
}

impl BrokenPanel {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            focus: cx.focus_handle(),
        }
    }
}

impl Focusable for BrokenPanel {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl EventEmitter<PanelEvent> for BrokenPanel {}

impl BasePanel for BrokenPanel {
    fn panel_name(&self) -> &'static str {
        "broken-panel"
    }
}

impl Panel for BrokenPanel {}

impl Render for BrokenPanel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
