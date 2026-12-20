use freya::animation::*;
use freya::prelude::*;

use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

/// Launch Stage signature: a short lime bar followed by a tracked uppercase eyebrow.
pub fn stage_eyebrow(text: impl Into<String>) -> Rect {
    let text = text.into();
    rect()
        .horizontal()
        .spacing(10.)
        .cross_align(Alignment::Center)
        .child(
            rect()
                .width(Size::px(28.))
                .height(Size::px(4.))
                .corner_radius(rounded(999.))
                .background(colors::brand()),
        )
        .child(
            label()
                .text(text)
                .font_size(text_size(13.))
                .font_weight(FontWeight::BOLD)
                .letter_spacing(2.4)
                .color(colors::brand()),
        )
}

pub fn stage_title(text: impl Into<String>, size: f32) -> Label {
    label()
        .text(text.into())
        .font_size(text_size(size))
        .line_height(1.08)
        .font_weight(FontWeight::BOLD)
        .color(colors::fg_strong())
}

pub fn stage_subtitle(text: impl Into<String>) -> Label {
    label()
        .text(text.into())
        .font_size(text_size(16.))
        .line_height(1.5)
        .color(colors::fg_secondary())
}

/// Left-aligned editorial page hero with an oversized headline.
pub fn stage_hero(
    eyebrow: impl Into<String>,
    title: impl Into<String>,
    subtitle: impl Into<String>,
) -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(10.)
        .child(stage_eyebrow(eyebrow))
        .child(stage_title(title, 44.))
        .child(stage_subtitle(subtitle))
}

/// Editorial hero with a trailing slot (primary button, metric, badge).
pub fn stage_hero_row(
    eyebrow: impl Into<String>,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    trailing: impl IntoElement,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::End)
        .spacing(20.)
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.0))
                .spacing(10.)
                .child(stage_eyebrow(eyebrow))
                .child(stage_title(title, 44.))
                .child(stage_subtitle(subtitle)),
        )
        .child(trailing)
}

/// Brand-tinted full-width banner used by section landing pages.
pub fn stage_banner(
    eyebrow: impl Into<String>,
    title: impl Into<String>,
    subtitle: impl Into<String>,
    trailing: impl IntoElement,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(24.)
        .padding(Gaps::new(26., 28., 26., 28.))
        .corner_radius(rounded(24.))
        .background(colors::brand().with_a(24))
        .border(border_all_color(1., colors::brand().with_a(96)))
        .child(
            rect()
                .width(Size::px(5.))
                .height(Size::px(92.))
                .corner_radius(rounded(999.))
                .background(colors::brand()),
        )
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.0))
                .spacing(8.)
                .child(stage_eyebrow(eyebrow))
                .child(stage_title(title, 40.))
                .child(
                    label()
                        .text(subtitle.into())
                        .font_size(text_size(15.))
                        .line_height(1.45)
                        .color(colors::fg_secondary()),
                ),
        )
        .child(trailing)
}

/// Split header: title on the left, supporting copy on the right.
pub fn stage_split_header(
    eyebrow: impl Into<String>,
    title: impl Into<String>,
    subtitle: impl Into<String>,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::End)
        .spacing(32.)
        .padding(Gaps::new(0., 0., 14., 0.))
        .border(
            Border::new()
                .fill(colors::component_border())
                .width(BorderWidth {
                    top: 0.,
                    right: 0.,
                    bottom: 1.,
                    left: 0.,
                }),
        )
        .child(
            rect()
                .vertical()
                .width(Size::flex(0.9))
                .spacing(8.)
                .child(stage_eyebrow(eyebrow))
                .child(stage_title(title, 34.)),
        )
        .child(
            label()
                .text(subtitle.into())
                .width(Size::flex(1.0))
                .font_size(text_size(14.))
                .line_height(1.5)
                .color(colors::fg_secondary()),
        )
}

/// Terminal-style header for log and developer surfaces.
pub fn stage_console_header(
    eyebrow: impl Into<String>,
    title: impl Into<String>,
    subtitle: impl Into<String>,
) -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(8.)
        .padding(Gaps::new(18., 20., 18., 20.))
        .corner_radius(rounded(16.))
        .background(colors::page_elevated())
        .border(border_all_color(1., colors::component_border()))
        .child(
            rect()
                .horizontal()
                .spacing(8.)
                .cross_align(Alignment::Center)
                .child(
                    rect()
                        .width(Size::px(8.))
                        .height(Size::px(8.))
                        .corner_radius(rounded(999.))
                        .background(colors::brand()),
                )
                .child(
                    label()
                        .text(format!("$ {}", eyebrow.into()))
                        .font_family(crate::theme::mono_font())
                        .font_size(text_size(12.))
                        .color(colors::brand()),
                ),
        )
        .child(
            label()
                .text(title.into())
                .font_size(text_size(32.))
                .font_weight(FontWeight::BOLD)
                .color(colors::fg_strong()),
        )
        .child(
            label()
                .text(subtitle.into())
                .font_size(text_size(13.))
                .line_height(1.45)
                .color(colors::fg_secondary()),
        )
}

/// Elevated stage panel for grouping page content.
pub fn stage_panel() -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(16.)
        .padding(Gaps::new_all(22.))
        .corner_radius(rounded(20.))
        .background(colors::page_elevated())
        .border(border_all_color(1., colors::component_border()))
}

/// Lighter card for individual items inside a stage panel or grid.
pub fn stage_card() -> Rect {
    rect()
        .vertical()
        .width(Size::fill())
        .spacing(8.)
        .padding(Gaps::new_all(16.))
        .corner_radius(rounded(14.))
        .background(colors::component_bg())
        .border(border_all_color(1., colors::component_border()))
}

/// Big number with a caption, used in stat rails and summary tiles.
pub fn stage_metric(value: impl Into<String>, caption: impl Into<String>) -> Rect {
    rect()
        .vertical()
        .spacing(2.)
        .padding(Gaps::new(14., 16., 14., 16.))
        .corner_radius(rounded(14.))
        .background(colors::component_bg())
        .border(border_all_color(1., colors::component_border()))
        .child(
            label()
                .text(value.into())
                .font_size(text_size(28.))
                .font_weight(FontWeight::BOLD)
                .color(colors::fg_strong()),
        )
        .child(
            label()
                .text(caption.into())
                .font_size(text_size(12.))
                .color(colors::fg_secondary()),
        )
}

/// Small brand-tinted pill for state labels.
pub fn stage_badge(text: impl Into<String>) -> Rect {
    rect()
        .horizontal()
        .center()
        .padding(Gaps::new_symmetric(4., 10.))
        .corner_radius(rounded(999.))
        .background(colors::brand().with_a(30))
        .border(border_all_color(1., colors::brand().with_a(110)))
        .child(
            label()
                .text(text.into())
                .font_size(text_size(11.))
                .font_weight(FontWeight::BOLD)
                .letter_spacing(1.2)
                .color(colors::brand()),
        )
}

pub fn stage_rule() -> Rect {
    rect()
        .width(Size::fill())
        .height(Size::px(1.))
        .background(colors::component_border())
}

/// Fades and slides its children in whenever `dep` changes (version / instance switch).
#[derive(PartialEq)]
pub struct StageSwap {
    pub dep: i64,
    pub children: Vec<Element>,
}

impl StageSwap {
    pub fn new(dep: i64, children: Vec<Element>) -> Self {
        Self { dep, children }
    }
}

impl Component for StageSwap {
    fn render(&self) -> impl IntoElement {
        let swap = use_animation_with_dependencies(&self.dep, |conf, _| {
            conf.on_creation(OnCreation::Run);
            conf.on_change(OnChange::Rerun);
            AnimNum::new(0., 1.)
                .time(320)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let p = swap.get().value();
        rect()
            .width(Size::fill())
            .height(Size::fill())
            .offset_x((1.0 - p) * 22.0)
            .opacity(0.35 + 0.65 * p)
            .children(self.children.clone())
    }
}
