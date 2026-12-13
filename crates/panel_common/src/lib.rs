use actions::ResetLayout;
use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent, PanelInfo, PanelState, register_panel};
use gpui_kit::component::dock::{Panel, panel_handle};
use gpui_kit::prelude::*;
use gpui_kit::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

pub trait RestorabelPanel: Panel + 'static {
    const PANEL_NAME: &'static str;
    type State: Serialize + DeserializeOwned;
    fn dump_panel(&self, cx: &App) -> PanelState {
        let mut state = PanelState::new(Self::PANEL_NAME);
        if let Ok(value) = serde_json::to_value(self.dump_state(cx)) {
            state.info = PanelInfo::panel(value);
        }
        state
    }
    fn dump_state(&self, cx: &App) -> Self::State;
    fn restore(state: Option<Self::State>, cx: &mut App) -> Option<Entity<Self>>;
    fn register_restorable(cx: &mut App) {
        register_panel(cx, Self::PANEL_NAME, move |content, _, cx| {
            let state = if let PanelInfo::Panel(value) = &content.state().info {
                match serde_json::from_value::<Self::State>(value.to_owned()) {
                    Ok(state) => Some(state),
                    Err(err) => {
                        tracing::warn!(%err, "Failed to deserialize state for panel {}", Self::PANEL_NAME);
                        None
                    }
                }
            } else {
                None
            };
            if let Some(panel) = Self::restore(state, cx) {
                panel_handle(panel)
            } else {
                tracing::warn!(
                    "panel '{}' failed to restore; rendering a broken panel instead",
                    Self::PANEL_NAME
                );
                panel_handle(BrokenPanel::new(cx))
            }
        });
    }
}

pub fn init(cx: &mut App) {
    register_panel(cx, BrokenPanel::PANEL_NAME, |_, _, cx| {
        panel_handle(BrokenPanel::new(cx))
    });
    register_panel(cx, "", |_, _, cx| panel_handle(BrokenPanel::new(cx)));
}

struct BrokenPanel {
    focus: FocusHandle,
}

impl RestorabelPanel for BrokenPanel {
    const PANEL_NAME: &'static str = "broken-panel";

    type State = ();

    fn dump_state(&self, _: &App) -> Self::State {
        ()
    }

    fn restore(_: Option<Self::State>, cx: &mut App) -> Option<Entity<Self>> {
        Some(BrokenPanel::new(cx))
    }
}

impl BrokenPanel {
    pub fn new(cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self {
            focus: cx.focus_handle(),
        })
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
        Self::PANEL_NAME
    }
    fn dump(&self, cx: &App) -> PanelState {
        Self::dump_panel(&self, cx)
    }
}

impl Panel for BrokenPanel {
    fn title(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl Render for BrokenPanel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.focus.focus(window, cx);
        window.dispatch_action(Box::new(ResetLayout), cx);
        div().track_focus(&self.focus)
    }
}
