use super::theme::Palette;
use crate::updater::AvailableUpdate;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, Image, IntoElement, ParentElement,
    SharedString, Styled,
    assets::IconName,
    component::{
        Disableable,
        button::{Button, ButtonVariants},
    },
    div, ease_out_quint, img, linear_color_stop, linear_gradient,
    prelude::FluentBuilder,
    px, relative,
};
use std::sync::Arc;
use std::time::Duration;

pub struct HeaderProps<'a> {
    pub logo: Arc<Image>,
    pub compact: bool,
    pub completed_steps: usize,
    pub total_steps: usize,
    pub progress_from: f32,
    pub progress_to: f32,
    pub progress_epoch: u64,
    pub pending_installs: usize,
    pub update: Option<&'a AvailableUpdate>,
    pub updating: bool,
}

pub fn render_header<V: 'static>(
    props: HeaderProps<'_>,
    cx: &mut Context<V>,
    on_open_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_reload_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_install_all: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_apply_update: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> AnyElement {
    let pad_x = if props.compact { px(14.0) } else { px(28.0) };
    let from = props.progress_from.clamp(0.0, 1.0);
    let to = props.progress_to.clamp(0.0, 1.0);
    let anim_id = SharedString::from(format!("progress-{}", props.progress_epoch));

    let progress_fill = div()
        .h_full()
        .rounded_full()
        .bg(linear_gradient(
            90.0,
            linear_color_stop(Palette::accent(), 0.0),
            linear_color_stop(Palette::accent_purple(), 1.0),
        ))
        .with_animation(
            anim_id,
            Animation::new(Duration::from_millis(450)).with_easing(ease_out_quint()),
            move |el, delta| {
                let pct = (from + (to - from) * delta).clamp(0.0, 1.0);
                el.w(relative(pct))
            },
        );

    let update_button = props.update.map(|upd| {
        let label = if props.compact {
            format!("v{}", upd.version)
        } else {
            format!("Actualizar a v{}", upd.version)
        };
        Button::new("btn-update")
            .outline()
            .label(label)
            .icon(IconName::Sparkles)
            .loading(props.updating)
            .on_click(cx.listener(move |this, _, _, cx| on_apply_update(this, cx)))
    });

    div()
        .w_full()
        .flex_shrink_0()
        .bg(Palette::header())
        .border_b_1()
        .border_color(Palette::border())
        .flex()
        .flex_col()
        .child(
            div()
                .w_full()
                .max_w(px(1020.0))
                .mx_auto()
                .px(pad_x)
                .pt_4()
                .pb_3p5()
                .flex()
                .flex_col()
                .gap_3p5()
                // Fila superior: logo + título + acciones
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .min_w_0()
                                .child(
                                    img(props.logo)
                                        .size(px(40.0))
                                        .flex_shrink_0()
                                        .rounded_lg(),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_xl()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Palette::text())
                                                .child("SetUpper"),
                                        )
                                        .when(!props.compact, |this| {
                                            this.child(
                                                div()
                                                    .text_xs()
                                                    .text_color(Palette::text_subtle())
                                                    .truncate()
                                                    .child(format!(
                                                        "Configura tu Windows paso a paso · v{}",
                                                        env!("CARGO_PKG_VERSION")
                                                    )),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_1p5()
                                .flex_shrink_0()
                                .when_some(update_button, |this, btn| this.child(btn))
                                .child(
                                    Button::new("btn-open-catalog")
                                        .ghost()
                                        .icon(IconName::FolderOpen)
                                        .tooltip("Abrir catálogo (catalog.json)")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            on_open_catalog(this, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-reload-catalog")
                                        .ghost()
                                        .icon(IconName::RefreshCw)
                                        .tooltip("Recargar catálogo")
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            on_reload_catalog(this, cx);
                                        })),
                                )
                                .child(
                                    Button::new("btn-install-all")
                                        .primary()
                                        .label(if props.compact {
                                            "Todo"
                                        } else {
                                            "Instalar todo"
                                        })
                                        .icon(IconName::Download)
                                        .disabled(props.pending_installs == 0)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            on_install_all(this, cx);
                                        })),
                                ),
                        ),
                )
                // Fila de progreso
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .text_xs()
                                .child(
                                    div()
                                        .text_color(Palette::text_muted())
                                        .child(format!(
                                            "{} de {} pasos completados",
                                            props.completed_steps, props.total_steps
                                        )),
                                )
                                .child(
                                    div()
                                        .text_color(Palette::text_subtle())
                                        .child(format!("{}%", (to * 100.0).round() as u32)),
                                ),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(4.0))
                                .rounded_full()
                                .bg(Palette::chip_bg())
                                .overflow_hidden()
                                .child(progress_fill),
                        ),
                ),
        )
        .into_any_element()
}
