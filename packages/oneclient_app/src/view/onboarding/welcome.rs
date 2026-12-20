use freya::animation::*;
use freya::prelude::*;
use freya::router::RouterContext;

use crate::hooks::use_onboarding_selection;
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;
use crate::view::onboarding::{onboarding_compact, onboarding_nav_action};

const SOFT_EDGE: f32 = 12.;
const TITLE_SHARE: f32 = 0.7;

#[derive(PartialEq)]
pub struct OnboardingWelcome;

impl Component for OnboardingWelcome {
    fn render(&self) -> impl IntoElement {
        let selection = use_onboarding_selection();
        let next = if *selection.picks_location.read() {
            Route::OnboardingLocation {}
        } else {
            Route::OnboardingTerms {}
        };

        let intro = use_animation(|conf| {
            conf.on_creation(OnCreation::Run);
            AnimNum::new(0., 1.)
                .time(2400)
                .ease(Ease::InOut)
                .function(Function::Sine)
        });
        let progress = intro.get().value();
        let written = (progress / TITLE_SHARE).min(1.);
        let rest = ((progress - TITLE_SHARE) / (1. - TITLE_SHARE)).clamp(0., 1.);

        let mut chrome = selection.chrome_opacity;
        use_side_effect_with_deps(&rest, move |&rest| chrome.set_if_modified(rest));
        use_drop(move || chrome.set_if_modified(1.));

        let compact = onboarding_compact();
        let side_padding = if compact { 40. } else { 72. };
        let headline_size = if compact { 52. } else { 88. };
        let headline_width = if compact { 620. } else { 900. };
        let perks_row = if compact {
            rect().vertical().cross_align(Alignment::Start)
        } else {
            rect().horizontal().cross_align(Alignment::Center)
        };
        let perks: Vec<Element> = [
            t("oneclient.onboarding.welcome.perk_offline"),
            t("oneclient.onboarding.welcome.perk_launch"),
            t("oneclient.onboarding.welcome.perk_vicplus"),
        ]
        .into_iter()
        .map(|perk| {
            rect()
                .horizontal()
                .cross_align(Alignment::Center)
                .spacing(10.)
                .padding(Gaps::new_symmetric(10., 16.))
                .background(colors::card())
                .border(border_all_color(1., colors::component_border()))
                .corner_radius(rounded(999.))
                .child(
                    rect()
                        .width(Size::px(8.))
                        .height(Size::px(8.))
                        .corner_radius(rounded(999.))
                        .background(colors::brand()),
                )
                .child(
                    label()
                        .text(perk)
                        .font_size(text_size(15.))
                        .font_weight(FontWeight::MEDIUM)
                        .color(colors::fg_primary()),
                )
                .into_element()
        })
        .collect();

        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .content(Content::Flex)
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .main_align(Alignment::Center)
                    .cross_align(Alignment::Start)
                    .padding(Gaps::new(0., side_padding, 0., side_padding))
                    .spacing(14.)
                    .child(
                        rect()
                            .width(Size::px(56.))
                            .height(Size::px(4.))
                            .corner_radius(rounded(999.))
                            .background(colors::brand())
                            .opacity(rest),
                    )
                    .child(
                        label()
                            .text(t("oneclient.onboarding.welcome.eyebrow"))
                            .font_size(text_size(14.))
                            .font_weight(FontWeight::BOLD)
                            .letter_spacing(2.4)
                            .color(colors::brand())
                            .opacity(rest),
                    )
                    .child(
                        label()
                            .text(t("oneclient.onboarding.welcome.title"))
                            .max_width(Size::px(headline_width))
                            .font_size(text_size(headline_size))
                            .line_height(1.04)
                            .font_weight(FontWeight::BOLD)
                            .color(write_on(colors::fg_strong(), written)),
                    )
                    .child(
                        label()
                            .text(t("oneclient.onboarding.welcome.subtitle"))
                            .max_width(Size::px(640.))
                            .font_size(text_size(20.))
                            .line_height(1.5)
                            .color(colors::fg_secondary())
                            .opacity(rest),
                    )
                    .child(
                        perks_row
                            .spacing(12.)
                            .margin(Gaps::new(12., 0., 0., 0.))
                            .opacity(rest)
                            .children(perks),
                    ),
            )
            .child(
                rect()
                    .width(Size::fill())
                    .opacity(rest)
                    .child(onboarding_nav_action(
                        None,
                        t("oneclient.onboarding.welcome.cta"),
                        true,
                        move |()| {
                            let _ = RouterContext::get().replace(next.clone());
                        },
                    )),
            )
    }
}

fn write_on(color: Color, written: f32) -> Fill {
    if written >= 1. {
        return color.into();
    }
    let edge = written * (100. + SOFT_EDGE);
    LinearGradient::new()
        .angle(-90.)
        .stop((color, (edge - SOFT_EDGE).max(0.)))
        .stop((colors::with_alpha(color, 0), edge.min(100.)))
        .into()
}
