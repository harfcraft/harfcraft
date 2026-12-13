use actions::ResetLayout;
use dummypanel::DummyPanel;
use gpui_kit::base::dock::{DockArea, DockAreaState, DockLayout, DockPlacement};
use gpui_kit::base::v_flex;
use gpui_kit::component::dock::{DockSkin, panel_handle};
use gpui_kit::prelude::*;
use gpui_kit::*;
use project::Project;
use projects_registry::ProjectsRegistry;
use workspace_session::WorkspaceSession;

const DOCK_VERSION: usize = 1;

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
        let id = project.id();
        let session = WorkspaceSession::load(project.path());
        cx.on_release(move |this, cx| {
            this.save_session(cx);
            ProjectsRegistry::remove(id, cx);
        })
        .detach();
        let project = cx.new(|_| project);
        ProjectsRegistry::set(id, project.clone(), cx);
        let dock = Self::new_dock(session.dock_state, project.clone(), window, cx);
        Self {
            name: project.read(cx).name().into(),
            project,
            dock,
            focus: cx.focus_handle(),
        }
    }
    fn new_dock(
        state: Option<DockAreaState>,
        project: Entity<Project>,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<DockArea> {
        let (dock, _) = DockSkin::dock_area("workspace-dock", Some(DOCK_VERSION), window, cx);
        dock.update(cx, |dock, cx| {
            if let Some(dock_state) = state {
                match dock.load(dock_state, window, cx) {
                    Ok(_) => return cx.notify(),
                    Err(err) => tracing::error!(%err, "Failed to load dock state"),
                }
            }
            // New dock layout
            let explorer =
                cx.new(|cx| DummyPanel::new("Explorer", "Explorer files", project.clone(), cx));
            let glyphs = cx.new(|cx| DummyPanel::new("Glyphs", "Font Glyphs", project, cx));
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
            cx.notify();
        });
        dock
    }
    pub fn save_session(&self, cx: &mut App) {
        let dock_state = self.dock.read(cx).dump(cx);
        let session = WorkspaceSession::new(self.project.read(cx).path().to_path_buf(), dock_state);
        if let Err(err) = session.save() {
            tracing::error!("Failed to save workspace session {err}");
        } else {
            tracing::info!("Workspace session saved successfully");
        }
    }
    fn on_reset_layout(&mut self, _: &ResetLayout, window: &mut Window, cx: &mut Context<Self>) {
        tracing::info!("Reset dock layout requested");
        let dock = Self::new_dock(None, self.project.clone(), window, cx);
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
