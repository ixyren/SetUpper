use super::theme::{Palette, category_icon, category_tint, category_tint_soft};
use crate::catalog::Program;
use crate::installer::InstallStatus;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled,
    assets::IconName,
    component::{
        Disableable, Icon,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        spinner::Spinner,
    },
    div, ease_out_quint,
    prelude::FluentBuilder,
    px,
};
use std::time::Duration;

#[allow(clippy::too_many_arguments)]
pub fn render_program_card<V: 'static>(
    program: &Program,
    index: usize,
    anim_epoch: u64,
    selected: bool,
    status: &InstallStatus,
    is_detail_open: bool,
    cx: &mut Context<V>,
    on_toggle_select: impl Fn(&mut V, String, &mut Context<V>) + 'static,
    on_open_detail: impl Fn(&mut V, String, &mut Context<V>) + 'static,
    on_open_repo: impl Fn(&mut V, String, &mut Context<V>) + 'static,
    on_install: impl Fn(&mut V, String, &mut Context<V>) + 'static,
) -> AnyElement {
    let prog_id = program.id.clone();
    let prog_id_sel = prog_id.clone();
    let prog_id_det = prog_id.clone();
    let prog_id_inst = prog_id.clone();
    let repo_url = program.repo_url.clone();
    let has_winget = program.winget_id.is_some();

    let border_color = if is_detail_open || selected {
        Palette::border_accent()
    } else {
        Palette::border()
    };

    let status_pill = match status {
        InstallStatus::Idle => None,
        InstallStatus::Queued => Some(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .py_0p5()
                .rounded_full()
                .bg(Palette::chip_bg())
                .text_xs()
                .text_color(Palette::text_muted())
                .child("En cola"),
        ),
        InstallStatus::Installing => Some(
            div()
                .flex()
                .items_center()
                .gap_1p5()
                .px_2()
                .py_0p5()
                .rounded_full()
                .bg(Palette::accent_soft())
                .text_xs()
                .text_color(Palette::accent())
                .child(Spinner::new().color(Palette::accent()))
                .child("Instalando"),
        ),
        InstallStatus::Installed => Some(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .py_0p5()
                .rounded_full()
                .bg(Palette::success_soft())
                .text_xs()
                .text_color(Palette::success())
                .child(Icon::new(IconName::Check).text_color(Palette::success()))
                .child("Instalado"),
        ),
        InstallStatus::Failed(_) => Some(
            div()
                .flex()
                .items_center()
                .gap_1()
                .px_2()
                .py_0p5()
                .rounded_full()
                .bg(Palette::danger_soft())
                .text_xs()
                .text_color(Palette::danger())
                .child(Icon::new(IconName::CircleAlert).text_color(Palette::danger()))
                .child("Error"),
        ),
    };

    let error_hint = match status {
        InstallStatus::Failed(msg) => Some(
            div()
                .text_xs()
                .text_color(Palette::danger())
                .truncate()
                .child(msg.clone()),
        ),
        _ => None,
    };

    let is_busy = matches!(status, InstallStatus::Installing | InstallStatus::Queued);
    let is_installed = matches!(status, InstallStatus::Installed);

    let install_label = if !has_winget {
        "Solo repositorio"
    } else if is_installed {
        "Reinstalar"
    } else if matches!(status, InstallStatus::Installing) {
        "Instalando..."
    } else if matches!(status, InstallStatus::Queued) {
        "En cola"
    } else {
        "Instalar"
    };

    let card = div()
        .id(SharedString::from(format!("card-{prog_id}")))
        .w(px(292.0))
        .min_h(px(214.0))
        .p_4()
        .rounded_xl()
        .bg(Palette::surface())
        .border_1()
        .border_color(border_color)
        .hover(|s| {
            s.bg(Palette::surface_hover())
                .border_color(Palette::border_hover())
        })
        .flex()
        .flex_col()
        .justify_between()
        .gap_3()
        // Zona superior (clicable para abrir detalle)
        .child(
            div()
                .id(SharedString::from(format!("card-body-{prog_id}")))
                .flex()
                .flex_col()
                .gap_2p5()
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_open_detail(this, prog_id_det.clone(), cx);
                }))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_2()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .min_w_0()
                                .child(
                                    div()
                                        .size(px(36.0))
                                        .flex_shrink_0()
                                        .rounded_lg()
                                        .bg(category_tint_soft(&program.category))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            Icon::new(category_icon(&program.category))
                                                .text_color(category_tint(&program.category)),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Palette::text())
                                                .truncate()
                                                .child(program.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(Palette::text_subtle())
                                                .child(program.category.clone()),
                                        ),
                                ),
                        )
                        .when(has_winget, |this| {
                            this.child(
                                div()
                                    .id(SharedString::from(format!("chk-wrap-{prog_id}")))
                                    .on_click(|_, _, cx| cx.stop_propagation())
                                    .child(
                                        Checkbox::new(SharedString::from(format!("chk-{prog_id}")))
                                            .checked(selected)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                on_toggle_select(this, prog_id_sel.clone(), cx);
                                            })),
                                    ),
                            )
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .line_height(px(17.0))
                        .h(px(34.0))
                        .overflow_hidden()
                        .text_color(Palette::text_muted())
                        .child(program.description.clone()),
                )
                // Tags + badge open source + estado
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_1p5()
                        .when(program.open_source, |this| {
                            this.child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(Palette::success_soft())
                                    .text_xs()
                                    .text_color(Palette::success())
                                    .child("Open source"),
                            )
                        })
                        .children(program.tags.iter().take(3).map(|t| {
                            div()
                                .px_1p5()
                                .py_0p5()
                                .rounded_sm()
                                .bg(Palette::chip_bg())
                                .text_xs()
                                .text_color(Palette::text_muted())
                                .child(t.clone())
                        }))
                        .when_some(status_pill, |this, p| this.child(p)),
                )
                .when_some(error_hint, |this, e| this.child(e)),
        )
        // Acciones inferiores
        .child(
            div()
                .pt_2p5()
                .border_t_1()
                .border_color(Palette::border())
                .flex()
                .items_center()
                .justify_between()
                .gap_2()
                .child(
                    Button::new(SharedString::from(format!("repo-{prog_id}")))
                        .ghost()
                        .label("Repositorio")
                        .icon(IconName::ExternalLink)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_open_repo(this, repo_url.clone(), cx);
                        })),
                )
                .child(if has_winget {
                    Button::new(SharedString::from(format!("inst-{prog_id}")))
                        .primary()
                        .label(install_label)
                        .icon(if is_installed {
                            IconName::Check
                        } else {
                            IconName::Download
                        })
                        .disabled(is_busy)
                        .loading(matches!(status, InstallStatus::Installing))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_install(this, prog_id_inst.clone(), cx);
                        }))
                } else {
                    Button::new(SharedString::from(format!("inst-{prog_id}")))
                        .ghost()
                        .label(install_label)
                        .icon(IconName::Package)
                        .disabled(true)
                }),
        );

    // Animación sutil de entrada escalonada al cargar o cambiar el filtro
    let delay_factor = (index.min(10) as f32) * 0.04;
    let duration_ms = 220 + (index.min(8) as u64) * 35;
    let anim_id = SharedString::from(format!("anim-{prog_id}-{anim_epoch}"));
    card.with_animation(
        anim_id,
        Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
        move |el, delta| {
            let t = ((delta - delay_factor) / (1.0 - delay_factor).max(0.01)).clamp(0.0, 1.0);
            el.opacity(t).mt(px((1.0 - t) * 10.0))
        },
    )
    .into_any_element()
}
