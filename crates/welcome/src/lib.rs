use actions::{LoadWorkspace, PickWorkspaceFile, PickWorkspaceFolder};
use common::constants::{APP_DESCRIPTION, APP_NAME};
use gpui_kit::assets::IconName;
use gpui_kit::base::{StyledExt, h_flex, v_flex};
use gpui_kit::component::ActiveTheme;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::label::Label;
use gpui_kit::component::separator::Separator;
use gpui_kit::*;
use session::AppSession;
use std::path::PathBuf;

#[derive(IntoElement)]
pub struct Welcome {
    recent_projects: Vec<SharedString>,
    app_name: SharedString,
    app_description: SharedString,
}

impl Welcome {
    pub fn new(session: Entity<AppSession>, cx: &mut App) -> Self {
        Self {
            recent_projects: session
                .read(cx)
                .recent_projects
                .iter()
                .map(|path| path.to_string_lossy().into())
                .collect(),
            app_name: APP_NAME.into(),
            app_description: APP_DESCRIPTION.into(),
        }
    }
}

impl RenderOnce for Welcome {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .items_center()
            .items_stretch()
            .text_center()
            .w_128()
            .m_auto()
            .gap_2()
            .child(Label::new(self.app_name.clone()).text_3xl().font_bold())
            .child(
                Label::new(self.app_description.clone())
                    .text_sm()
                    .text_color(cx.theme().muted_foreground),
            )
            .child(
                Button::new("open-workspace-folder")
                    .ghost()
                    .label("Open UFO")
                    .icon(IconName::FolderOpen)
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(PickWorkspaceFolder), cx);
                    }),
            )
            .child(
                Button::new("open-workspace-file")
                    .ghost()
                    .label("Open DesignSpace")
                    .icon(IconName::File)
                    .on_click(|_, window, cx| {
                        window.dispatch_action(Box::new(PickWorkspaceFile), cx);
                    }),
            )
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .child(Separator::horizontal().flex_1())
                    .child(
                        Label::new("RECENT PROJECTS")
                            .text_color(cx.theme().muted_foreground)
                            .text_xs(),
                    )
                    .child(Separator::horizontal().flex_1()),
            )
            .children(
                self.recent_projects
                    .iter()
                    .enumerate()
                    .map(|(index, path)| {
                        let path_copy = path.clone();
                        Button::new(format!("load-project-{index}"))
                            .ghost()
                            .label(path.clone())
                            .on_click(move |_, window, cx| {
                                window.dispatch_action(
                                    Box::new(LoadWorkspace(PathBuf::from(path_copy.as_str()))),
                                    cx,
                                );
                            })
                    }),
            )
    }
}
