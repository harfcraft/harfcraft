mod dragged_workspace;

use actions::{LoadWorkspace, PickWorkspaceFile, PickWorkspaceFolder};
use common::constants::APP_NAME;
use gpui_kit::assets::IconName;
use gpui_kit::base::h_flex;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::label::Label;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::tab::{Tab, TabBar};
use gpui_kit::component::{ActiveTheme, Icon, Sizable, WindowExt};
use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{base::v_flex, component::TitleBar};
use project::Project;
use session::AppSession;
use statusbar::AppStatusbar;
use std::path::{Path, PathBuf};
use welcome::Welcome;
use workspace::Workspace;

use crate::dragged_workspace::DraggedWorkspace;

pub struct Workbench {
    app_name: SharedString,
    session: Entity<AppSession>,
    workspaces: Vec<Entity<Workspace>>,
    active_workspace: Option<usize>,
    focus: FocusHandle,
}

impl Focusable for Workbench {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Workbench {
    pub fn new(path: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let session = AppSession::load();
        if let Some(path) = path {
            cx.spawn_in(window, async move |this, cx| {
                this.update_in(cx, move |this, window, cx| {
                    this.load_workspace(&path, window, cx);
                })
            })
            .detach();
        }
        let session = cx.new(|_| session);
        let workbench = Self {
            app_name: APP_NAME.into(),
            session,
            workspaces: Vec::new(),
            active_workspace: None,
            focus: cx.focus_handle(),
        };
        workbench.focus.focus(window, cx);

        workbench
    }
    fn load_workspace(&mut self, path: &Path, window: &mut Window, cx: &mut Context<Self>) {
        match Project::from_path(path) {
            Ok(project) => {
                self.session.update(cx, |session, cx| {
                    session.record_project_open(project.path().to_path_buf());
                    cx.notify();
                });
                let workspace = cx.new(|cx| Workspace::new(project, window, cx));
                self.active_workspace = Some(self.workspaces.len());
                self.workspaces.push(workspace);
                cx.notify();
            }
            Err(err) => {
                tracing::error!("Failed to open project ({path:?}): {err}");
                self.session.update(cx, |session, cx| {
                    session.remove_project(path.to_path_buf());
                    cx.notify();
                });
                window.push_notification(
                    Notification::error(err.to_string())
                        .title(format!("Failed to open project {}", path.to_string_lossy())),
                    cx,
                );
            }
        }
    }
    fn on_pick_workspace_folder(
        &mut self,
        _: &PickWorkspaceFolder,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let paths = prompt.await.ok()?.ok()??;
            let path = paths.first()?;
            _ = this.update_in(cx, |this, window, cx| {
                this.load_workspace(path, window, cx);
            });
            Some(())
        })
        .detach();
    }
    fn on_pick_workspace_file(
        &mut self,
        _: &PickWorkspaceFile,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let prompt = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: None,
        });
        cx.spawn_in(window, async move |this, cx| {
            let paths = prompt.await.ok()?.ok()??;
            let path = paths.first()?;
            _ = this.update_in(cx, |this, window, cx| {
                this.load_workspace(path, window, cx);
            });
            Some(())
        })
        .detach();
    }
    fn on_load_workspace(
        &mut self,
        LoadWorkspace(path): &LoadWorkspace,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.load_workspace(path, window, cx);
    }
    fn switch_to_welcome(&mut self, cx: &mut Context<Self>) {
        self.active_workspace = None;
        cx.notify();
    }
    fn switch_workspace(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.workspaces.len() {
            return;
        }
        self.active_workspace = Some(index);
        cx.notify();
    }
    fn close_workspace(&mut self, index: usize, cx: &mut Context<Self>) {
        if index >= self.workspaces.len() {
            return;
        }
        self.workspaces.remove(index);
        self.active_workspace = match self.active_workspace {
            Some(i) if i > index => Some(i - 1),
            Some(i) if i == index => {
                (!self.workspaces.is_empty()).then(|| i.min(self.workspaces.len() - 1))
            }
            other => other,
        };
        cx.notify();
    }

    fn move_workspace(&mut self, from: usize, to: usize, cx: &mut Context<Self>) {
        if from == to || from >= self.workspaces.len() || to >= self.workspaces.len() {
            return;
        }
        let workspace = self.workspaces.remove(from);
        self.workspaces.insert(to, workspace);
        self.active_workspace = Some(to);
        cx.notify();
    }
}

impl Render for Workbench {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let workspace = self.active_workspace.map(|i| self.workspaces[i].clone());
        v_flex()
            .key_context(actions::WORKBENCH_CONTEXT)
            .on_action(cx.listener(Self::on_pick_workspace_folder))
            .on_action(cx.listener(Self::on_pick_workspace_file))
            .on_action(cx.listener(Self::on_load_workspace))
            .track_focus(&self.focus)
            .size_full()
            .child(
                TitleBar::new().child(
                    h_flex()
                        .gap_4()
                        .child(Label::new(self.app_name.clone()))
                        .child(
                            TabBar::new("workspaces-tab-bar")
                                .segmented()
                                .selected_index(
                                    self.active_workspace.unwrap_or(self.workspaces.len()),
                                )
                                .on_click(cx.listener(|this, &index: &usize, _, cx| {
                                    if index >= this.workspaces.len() {
                                        this.switch_to_welcome(cx);
                                    } else {
                                        this.switch_workspace(index, cx);
                                    }
                                }))
                                .children(self.workspaces.iter().enumerate().map(
                                    |(index, workspace)| {
                                        let workspace = workspace.read(cx);
                                        Tab::new()
                                            .label(workspace.name.clone())
                                            .pl_2()
                                            .prefix(
                                                Icon::new(match workspace.project.source() {
                                                    project::ProjectSource::UnifiedFontObject(
                                                        _,
                                                    ) => IconName::Package,
                                                    project::ProjectSource::DesignSpace(_) => {
                                                        IconName::Layers2
                                                    }
                                                })
                                                .small(),
                                            )
                                            .suffix(
                                                Button::new(format!("close-workspace-{index}"))
                                                    .small()
                                                    .ghost()
                                                    .icon(IconName::Close)
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.close_workspace(index, cx);
                                                            cx.stop_propagation();
                                                        },
                                                    )),
                                            )
                                            .on_drag(
                                                DraggedWorkspace::new(
                                                    index,
                                                    workspace.name.clone(),
                                                ),
                                                |drag, _, _, cx| cx.new(|_| drag.clone()),
                                            )
                                            .drag_over::<DraggedWorkspace>(
                                                move |style, drag, _, cx| {
                                                    if drag.index > index {
                                                        style
                                                            .rounded_none()
                                                            .border_l_2()
                                                            .border_color(cx.theme().drag_border)
                                                    } else if drag.index < index {
                                                        style
                                                            .rounded_none()
                                                            .border_r_2()
                                                            .border_color(cx.theme().drag_border)
                                                    } else {
                                                        style.bg(cx.theme().drop_target)
                                                    }
                                                },
                                            )
                                            .on_drop(cx.listener::<DraggedWorkspace>(
                                                move |this, drag, _, cx| {
                                                    this.move_workspace(drag.index, index, cx)
                                                },
                                            ))
                                    },
                                ))
                                .child(Tab::new().icon(IconName::Plus)),
                        ),
                ),
            )
            .when_none(&workspace, |this| {
                this.child(Welcome::new(self.session.clone(), cx))
            })
            .when_some(workspace.clone(), |this, workspace| {
                this.child(workspace.clone())
            })
            .child(AppStatusbar::new(workspace))
    }
}
