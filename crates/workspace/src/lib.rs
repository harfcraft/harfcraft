use actions::ResetLayout;
use explorer_panel::ExplorerPanel;
use glyphs_panel::GlyphsPanel;
use gpui_kit::base::dock::{DockArea, DockLayout, DockPlacement};
use gpui_kit::base::v_flex;
use gpui_kit::component::dock::{DockSkin, panel_handle};
use gpui_kit::prelude::*;
use gpui_kit::*;
use project::Project;

pub struct Workspace {
    pub name: SharedString,
    pub project: Entity<Project>,
    dock: Entity<DockArea>,
    focus: FocusHandle,
}

impl Focusable for Workspace {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Workspace {
    pub fn new(project: Project, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let project = cx.new(|_| project);
        let dock = Self::new_dock(project.clone(), window, cx);
        Self {
            name: project.read(cx).name().into(),
            project,
            dock,
            focus: cx.focus_handle(),
        }
    }
    fn new_dock(project: Entity<Project>, window: &mut Window, cx: &mut App) -> Entity<DockArea> {
        let (dock, _) = DockSkin::dock_area("workspace-dock", None, window, cx);
        dock.update(cx, |dock, cx| {
            let explorer = cx.new(|cx| ExplorerPanel::new(project.clone(), cx));
            let glyphs = cx.new(|cx| GlyphsPanel::new(project, window, cx));
            dock.set_dock(
                DockPlacement::Left,
                DockLayout::v_split()
                    .child(
                        DockLayout::tabs().panel_view(panel_handle(explorer), cx),
                        None,
                    )
                    .child(
                        DockLayout::tabs().panel_view(panel_handle(glyphs), cx),
                        None,
                    ),
                window,
                cx,
            );
            dock.set_dock_size(DockPlacement::Left, px(240.), window, cx);
            cx.notify();
        });
        dock
    }
    fn on_reset_layout(&mut self, _: &ResetLayout, window: &mut Window, cx: &mut Context<Self>) {
        tracing::info!("Reset dock layout requested");
        let dock = Self::new_dock(self.project.clone(), window, cx);
        self.dock = dock;
        cx.notify();
    }
}

impl Render for Workspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .key_context(actions::WORKSPACE_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_reset_layout))
            .size_full()
            .child(self.dock.clone())
    }
}
