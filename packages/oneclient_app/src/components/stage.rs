use freya::prelude::*;

use crate::components::{Icon, IconType};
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

fn stage_title(text: impl Into<String>, size: f32) -> Label {
    label()
        .text(text.into())
        .font_size(text_size(size))
        .line_height(1.08)
        .font_weight(FontWeight::BOLD)
        .color(colors::fg_strong())
}

fn stage_subtitle(text: impl Into<String>) -> Label {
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

/// One live reading inside a [`stage_stat_strip`]. `live` paints the value in the accent colour.
#[derive(Clone, PartialEq)]
pub struct StageStat {
    pub label: String,
    pub value: String,
    pub live: bool,
}

/// Quiet summary band split into equal readings by hairlines.
pub fn stage_stat_strip(stats: Vec<StageStat>) -> Rect {
    let mut strip = rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .padding(Gaps::new(16., 22., 16., 22.))
        .corner_radius(rounded(16.))
        .background(colors::card())
        .border(border_all_color(1., colors::component_border()));
    let total = stats.len();
    for (index, stat) in stats.into_iter().enumerate() {
        if index > 0 {
            strip = strip.child(
                rect()
                    .width(Size::px(1.))
                    .height(Size::px(30.))
                    .margin(Gaps::new(0., 18., 0., 18.))
                    .background(colors::component_border()),
            );
        }
        let value_color = if stat.live {
            colors::brand()
        } else {
            colors::fg_primary()
        };
        strip = strip.child(
            rect()
                .vertical()
                .width(if index + 1 == total {
                    Size::auto()
                } else {
                    Size::flex(1.0)
                })
                .spacing(4.)
                .child(
                    label()
                        .text(stat.label)
                        .font_size(text_size(10.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .letter_spacing(1.4)
                        .max_lines(1)
                        .text_overflow(TextOverflow::Ellipsis)
                        .color(colors::fg_secondary()),
                )
                .child(
                    label()
                        .text(stat.value)
                        .font_size(text_size(14.))
                        .font_weight(FontWeight::SEMI_BOLD)
                        .max_lines(1)
                        .text_overflow(TextOverflow::Ellipsis)
                        .color(value_color),
                ),
        );
    }
    strip
}

/// Grouped settings panel: rows share one surface and are split by hairline dividers.
pub fn stage_group(rows: Vec<Element>) -> Rect {
    let mut group = rect()
        .vertical()
        .width(Size::fill())
        .corner_radius(rounded(16.))
        .background(colors::card())
        .border(border_all_color(1., colors::component_border()))
        .overflow(Overflow::Clip);
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            group = group.child(
                rect()
                    .horizontal()
                    .width(Size::fill())
                    .padding(Gaps::new(0., 18., 0., 18.))
                    .child(
                        rect()
                            .width(Size::fill())
                            .height(Size::px(1.))
                            .background(colors::component_border()),
                    ),
            );
        }
        group = group.child(row);
    }
    group
}

/// A row inside a [`stage_group`]: icon tile, title and description, trailing control.
pub fn stage_group_row(
    icon: IconType,
    title: impl Into<String>,
    description: impl Into<String>,
    trailing: impl IntoElement,
) -> Rect {
    rect()
        .horizontal()
        .width(Size::fill())
        .content(Content::Flex)
        .cross_align(Alignment::Center)
        .spacing(14.)
        .padding(Gaps::new(14., 18., 14., 18.))
        .child(
            rect()
                .width(Size::px(38.))
                .height(Size::px(38.))
                .corner_radius(rounded(11.))
                .background(colors::component_bg())
                .border(border_all_color(1., colors::component_border()))
                .center()
                .child(Icon::new(icon).size(17.).color(colors::fg_secondary())),
        )
        .child(
            rect()
                .vertical()
                .width(Size::flex(1.0))
                .spacing(3.)
                .child(
                    label()
                        .text(title.into())
                        .font_size(text_size(14.5))
                        .font_weight(FontWeight::MEDIUM)
                        .color(colors::fg_primary()),
                )
                .child(
                    label()
                        .text(description.into())
                        .font_size(text_size(12.))
                        .line_height(1.45)
                        .color(colors::fg_secondary()),
                ),
        )
        .child(trailing)
}
