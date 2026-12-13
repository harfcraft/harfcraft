use common::constants::{APP_ID, APP_NAME};
use config::AppConfig;
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use std::path::PathBuf;
use workbench::Workbench;

pub fn run(path: Option<PathBuf>) {
    application().with_assets(assets::AllAssets).run(move |cx| {
        init(cx);
        actions::init();
        projects_registry::init(cx);
        panel_common::init(cx);
        explorer_panel::init(cx);
        glyphs_panel::init(cx);

        let config = AppConfig::load();
        let theme_name = config.theme().into();
        if let Err(err) = themes::init(cx, theme_name) {
            tracing::error!(%err);
        };
        cx.set_app_identity(APP_ID, APP_NAME);
        cx.activate(true);

        let window_options = WindowOptions {
            app_id: Some(APP_ID.into()),
            window_decorations: Some(gpui_kit::WindowDecorations::Client),
            ..TitleBar::window_options()
        };
        open_window(window_options, cx, |window, cx| {
            cx.new(|cx| Workbench::new(path, window, cx))
        })
        .detach_and_log_err(cx);
    });
}
