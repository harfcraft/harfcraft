use gpui_kit::assets::IconName;
use gpui_kit::base::dock::{Panel as BasePanel, PanelEvent};
use gpui_kit::base::input::InputState;
use gpui_kit::base::{ScrollbarAxis, h_flex, v_flex};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::dock::Panel;
use gpui_kit::component::input::Input;
use gpui_kit::component::list::ListItem;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use project::Project;
use std::ops::Range;

const PANEL_NAME: &'static str = "glyphs-panel";

#[derive(Clone)]
pub struct Glyph {
    name: SharedString,
    codepoint: SharedString,
}

pub struct GlyphsPanel {
    glyphs: Vec<Glyph>,
    filtered_glyphs: Vec<Glyph>,
    search_state: Entity<InputState>,
    scroll: UniformListScrollHandle,
    focus: FocusHandle,
}

impl GlyphsPanel {
    pub fn new(project: Entity<Project>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&project, |this, project, cx| {
            this.glyphs = Self::load_glyphs(project.read(cx).font());
            cx.notify();
        })
        .detach();
        let glyphs = Self::load_glyphs(project.read(cx).font());
        let search_state = cx.new(|cx| InputState::new(window, cx).placeholder("Search glyphs..."));
        cx.observe(&search_state, |this, search, cx| {
            let query = search.read(cx).value().to_lowercase();
            this.filtered_glyphs = this
                .glyphs
                .iter()
                .filter(|g| {
                    g.name.to_lowercase().contains(&query)
                        || g.codepoint.to_lowercase().contains(&query)
                })
                .cloned()
                .collect();
            cx.notify();
        })
        .detach();
        Self {
            filtered_glyphs: glyphs.clone(),
            glyphs,
            search_state,
            scroll: UniformListScrollHandle::new(),
            focus: cx.focus_handle(),
        }
    }
    fn load_glyphs(font: &norad::Font) -> Vec<Glyph> {
        font.iter_names()
            .filter_map(|n| font.get_glyph(n.as_str()).cloned())
            .map(|g| Glyph {
                name: g.name().to_string().into(),
                codepoint: g
                    .codepoints
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
                    .into(),
            })
            .collect()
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
        v_flex()
            .size_full()
            .p_2()
            .gap_2()
            .child(
                Input::new(&self.search_state)
                    .prefix(Icon::new(IconName::Search))
                    .when(!self.search_state.read(cx).value().is_empty(), |this| {
                        this.suffix(
                            Button::new("clear-glyphs-search")
                                .ghost()
                                .small()
                                .icon(IconName::Close)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.search_state.update(cx, |search, cx| {
                                        search.clean(window, cx);
                                    })
                                })),
                        )
                    }),
            )
            .child(
                div()
                    .size_full()
                    .scrollbar(&self.scroll, ScrollbarAxis::Vertical)
                    .child(
                        uniform_list(
                            "glyphs-list",
                            self.filtered_glyphs.len(),
                            cx.processor(|this, range: Range<usize>, _window, _cx| {
                                range
                                    .map(|i| {
                                        let g = &this.filtered_glyphs[i];
                                        ListItem::new(g.name.clone()).h_16().w_full().child(
                                            h_flex()
                                                .size_full()
                                                .p_1()
                                                .gap_1()
                                                .justify_between()
                                                .child(g.name.clone())
                                                .child(g.codepoint.clone()),
                                        )
                                    })
                                    .collect()
                            }),
                        )
                        .size_full()
                        .track_scroll(&self.scroll),
                    ),
            )
    }
}
