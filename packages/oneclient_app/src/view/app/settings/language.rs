use freya::prelude::*;

use super::{settings_grid, settings_page};
use crate::Route;
use crate::components::{Icon, IconType, stage_eyebrow};
use crate::hooks::{Actions, use_dispatch, use_settings_snapshot};
use crate::i18n::{t, tf};
use crate::layout::SearchItem;
use crate::theme::{colors, rounded, text_size};
use crate::translations;
use crate::ui::border_all_color;

#[derive(PartialEq)]
pub struct SettingsLanguage;

impl Component for SettingsLanguage {
    fn render(&self) -> impl IntoElement {
        let current = use_settings_snapshot().settings.language;
        let dispatch = use_dispatch();

        let tiles: Vec<Element> = translations::choices()
            .into_iter()
            .map(|code| {
                let is_selected = code == current;
                language_row(code, is_selected, dispatch.clone()).into_element()
            })
            .collect();

        settings_page()
            .child(stage_eyebrow(t(
                "oneclient.settings.language.section.available",
            )))
            .child(settings_grid(2, tiles))
            .into_element()
    }
}

fn language_row(code: Option<String>, is_selected: bool, dispatch: Actions) -> impl IntoElement {
    let (native, english) = translations::names(code.as_deref());
    let coverage = translations::coverage(code.as_deref());

    rect()
        .vertical()
        .width(Size::fill())
        .spacing(4.)
        .padding(Gaps::new_all(16.))
        .corner_radius(rounded(14.))
        .background(if is_selected {
            colors::brand().with_a(24)
        } else {
            colors::page_elevated()
        })
        .maybe(is_selected, |el| {
            el.border(border_all_color(1., colors::brand().with_a(120)))
        })
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| {
            let code = code.clone();
            dispatch.edit_settings(|settings| settings.language = code);
        })
        .child(
            rect()
                .horizontal()
                .width(Size::fill())
                .cross_align(Alignment::Center)
                .spacing(8.)
                .child(
                    label()
                        .text(native)
                        .width(Size::flex(1.0))
                        .font_size(text_size(18.))
                        .font_weight(FontWeight::BOLD)
                        .color(colors::fg_strong()),
                )
                .maybe_child(is_selected.then(|| {
                    Icon::new(IconType::Check)
                        .size(18.)
                        .color(colors::brand())
                        .into_element()
                })),
        )
        .maybe_child((!english.is_empty()).then(|| {
            label()
                .text(english)
                .font_size(text_size(12.))
                .color(colors::fg_secondary())
                .into_element()
        }))
        .maybe_child(coverage.map(|percentage| {
            label()
                .text(tf(
                    "oneclient.onboarding.language.localized",
                    &[&percentage],
                ))
                .font_size(text_size(12.))
                .color(if is_selected {
                    colors::brand()
                } else {
                    colors::fg_secondary()
                })
                .into_element()
        }))
        .into_element()
}

inventory::submit! {
    SearchItem {
        id: "language.select",
        icon: IconType::Globe01,
        title: "oneclient.layout.settings.tab.language",
        description: "oneclient.layout.search.language.select.description",
        keywords: &[
            "language", "locale", "english", "spanish", "french", "german", "russian",
            "japanese", "chinese",
        ],
        route: Route::SettingsLanguage {},
    }
}
