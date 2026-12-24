use super::theme::Palette;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, FontWeight, Image, IntoElement, ParentElement, Styled,
    component::spinner::Spinner,
    div, ease_in_out, ease_out_quint, img, px, relative,
};
use std::sync::Arc;
use std::time::Duration;

/// Pantalla animada de apertura que se muestra mientras SetUpper analiza el sistema.
pub fn render_splash(logo: Arc<Image>) -> AnyElement {
    let frame = div()
        .absolute()
        .size(px(114.0))
        .rounded(px(3.0))
        .border_1()
        .border_color(Palette::border_hover())
        .with_animation(
            "splash-frame",
            Animation::new(Duration::from_millis(1800))
                .repeat()
                .with_easing(ease_in_out),
            |el, delta| {
                let wave = if delta < 0.5 {
                    delta * 2.0
                } else {
                    (1.0 - delta) * 2.0
                };
                el.opacity(0.18 + wave * 0.37)
            },
        );

    let logo_block = div()
        .relative()
        .size(px(124.0))
        .flex()
        .items_center()
        .justify_center()
        .child(frame)
        .child(
            div()
                .size(px(96.0))
                .rounded(px(3.0))
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border_strong())
                .flex()
                .items_center()
                .justify_center()
                .child(img(logo).size(px(64.0)).rounded(px(3.0))),
        )
        .with_animation(
            "splash-logo-in",
            Animation::new(Duration::from_millis(480)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 18.0)),
        );

    let bar = div()
        .w(px(260.0))
        .h(px(5.0))
        .rounded_none()
        .bg(Palette::chip_bg())
        .border_1()
        .border_color(Palette::border())
        .overflow_hidden()
        .relative()
        .child(
            div()
                .absolute()
                .top_0()
                .h_full()
                .w(relative(0.36))
                .bg(Palette::accent())
                .with_animation(
                    "splash-bar",
                    Animation::new(Duration::from_millis(1150))
                        .repeat()
                        .with_easing(ease_in_out),
                    |el, delta| {
                        let left = -0.36 + delta * 1.36;
                        el.left(relative(left))
                    },
                ),
        );

    div()
        .flex_1()
        .w_full()
        .bg(Palette::bg())
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_5()
        .child(logo_block)
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap_1p5()
                .child(
                    div()
                        .text_2xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text())
                        .child("SetUpper"),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_sm()
                        .text_color(Palette::text_muted())
                        .child(Spinner::new().color(Palette::accent()))
                        .child("Analizando tu sistema y programas instalados..."),
                )
                .with_animation(
                    "splash-text-in",
                    Animation::new(Duration::from_millis(540)).with_easing(ease_out_quint()),
                    |el, delta| {
                        let t = ((delta - 0.12) / 0.88).clamp(0.0, 1.0);
                        el.opacity(t).mt(px((1.0 - t) * 12.0))
                    },
                ),
        )
        .child(bar)
        .into_any_element()
}
