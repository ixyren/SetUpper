use super::theme::{Palette, item_icon, parse_hex_color, step_icon};
use crate::catalog::{Item, Step};
use crate::gpu::GpuVendor;
use crate::icons;
use crate::installer::InstallStatus;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, BoxShadow, Context, FontWeight, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
    assets::IconName,
    component::{
        Disableable, Icon,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        spinner::Spinner,
    },
    div, ease_out_quint, hsla, img, point,
    prelude::FluentBuilder,
    px,
};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub struct StepViewProps<'a> {
    pub step: &'a Step,
    pub visible_items: &'a [&'a Item],
    pub index: usize,
    pub is_last: bool,
    pub is_current: bool,
    pub is_completed: bool,
    pub is_download_only: bool,
    pub is_expanded: bool,
    pub is_collapsing: bool,
    pub installed_count: usize,
    pub installable_count: usize,
    pub pending_in_step: usize,
    pub compact: bool,
    pub gpu: GpuVendor,
    pub anim_epoch: u64,
    pub expand_epoch: u64,
    pub statuses: &'a HashMap<String, InstallStatus>,
    pub selected_apps: &'a HashSet<String>,
}

#[allow(clippy::too_many_arguments)]
pub fn render_step<V: 'static>(
    props: StepViewProps<'_>,
    cx: &mut Context<V>,
    on_toggle_expand: impl Fn(&mut V, String, &mut Context<V>) + 'static,
    on_install_step: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_install_item: impl Fn(&mut V, String, &mut Window, &mut Context<V>) + Copy + 'static,
    on_open_url: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_toggle_select_app: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_toggle_select_step: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_toggle_select_group: impl Fn(&mut V, Vec<String>, &mut Context<V>) + Copy + 'static,
) -> AnyElement {
    let step_id = props.step.id.clone();
    let step_id_toggle = step_id.clone();
    let step_id_batch = step_id.clone();
    let step_id_sel = step_id.clone();

    let selected_in_step = props
        .visible_items
        .iter()
        .filter(|it| props.selected_apps.contains(&it.id))
        .count();
    let all_selected = !props.visible_items.is_empty() && selected_in_step == props.visible_items.len();
    let some_selected = selected_in_step > 0 && !all_selected;

    let rail = if props.is_completed {
        div()
            .w(px(22.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w(px(22.0))
                    .h(px(22.0))
                    .mt(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(18.0))
                            .rounded_full()
                            .bg(Palette::success_soft())
                            .border_1()
                            .border_color(Palette::success())
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .child(Icon::new(IconName::Check).text_color(Palette::success())),
                    ),
            )
            .when(!props.is_last, |this| {
                this.child(
                    div()
                        .flex_1()
                        .w(px(1.0))
                        .my_1()
                        .min_h(px(14.0))
                        .bg(Palette::border_success()),
                )
            })
    } else {
        div()
            .w(px(22.0))
            .flex_shrink_0()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w(px(22.0))
                    .h(px(22.0))
                    .mt(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(12.0))
                            .rounded_full()
                            .bg(Palette::dot_pending())
                            .border_1()
                            .border_color(Palette::dot_pending_border()),
                    ),
            )
            .when(!props.is_last, |this| {
                this.child(
                    div()
                        .flex_1()
                        .w(px(1.0))
                        .my_1()
                        .min_h(px(14.0))
                        .bg(Palette::rail_line()),
                )
            })
    };

    let card_bg = if props.is_current {
        Palette::surface_current()
    } else {
        Palette::surface()
    };
    let card_border = if props.is_current {
        Palette::border_strong()
    } else if props.is_completed {
        Palette::border_success()
    } else {
        Palette::border()
    };

    let step_icon_color = if props.is_completed {
        Palette::success()
    } else if props.is_current || props.is_expanded {
        Palette::text()
    } else {
        Palette::text_muted()
    };
    let step_icon_border = if props.is_completed {
        Palette::border_success()
    } else {
        Palette::border_strong()
    };

    let counter_text = if props.is_download_only {
        "Descarga manual".to_string()
    } else {
        format!(
            "{}/{} instalados",
            props.installed_count, props.installable_count
        )
    };

    let counter_color = if props.is_completed {
        Palette::success()
    } else {
        Palette::text_subtle()
    };

    let show_batch_btn = props.installable_count > 1 && props.pending_in_step > 0;
    let chevron = if props.is_expanded {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    let step_header = div()
        .id(SharedString::from(format!("step-hdr-{step_id}")))
        .w_full()
        .p_4()
        .cursor_pointer()
        .hover(|s| s.bg(Palette::surface_hover()))
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .on_click(cx.listener(move |this, _, _, cx| {
            on_toggle_expand(this, step_id_toggle.clone(), cx);
        }))
        .child(
            div()
                .flex()
                .items_start()
                .gap_3()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .id(SharedString::from(format!("sel-step-wrap-{step_id}")))
                        .pt(px(8.0))
                        .flex_shrink_0()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            Checkbox::new(SharedString::from(format!("sel-step-{step_id}")))
                                .checked(all_selected)
                                .indeterminate(some_selected)
                                .tooltip("Seleccionar o quitar toda la categoría")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    on_toggle_select_step(this, step_id_sel.clone(), cx);
                                })),
                        ),
                )
                .child(
                    div()
                        .size(px(34.0))
                        .flex_shrink_0()
                        .rounded(px(2.0))
                        .bg(Palette::row_bg())
                        .border_1()
                        .border_color(step_icon_border)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(step_icon(&step_id)).text_color(step_icon_color)),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text())
                                        .child(props.step.title.clone()),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded(px(2.0))
                                        .border_1()
                                        .border_color(if props.is_completed {
                                            Palette::border_success()
                                        } else {
                                            Palette::border()
                                        })
                                        .bg(if props.is_completed {
                                            Palette::success_soft()
                                        } else {
                                            Palette::chip_bg()
                                        })
                                        .text_xs()
                                        .text_color(counter_color)
                                        .child(counter_text),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(Palette::text_muted())
                                .child(props.step.description.clone()),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .when(show_batch_btn && !props.compact, |this| {
                    this.child(
                        div()
                            .id(SharedString::from(format!("batch-wrap-{step_id}")))
                            .on_click(|_, _, cx| cx.stop_propagation())
                            .child(
                                Button::new(SharedString::from(format!("inst-step-{step_id}")))
                                    .primary()
                                    .label(format!("Instalar paso ({})", props.pending_in_step))
                                    .icon(IconName::Download)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        on_install_step(this, step_id_batch.clone(), cx);
                                    })),
                            ),
                    )
                })
                .child(Icon::new(chevron).text_color(Palette::text_subtle())),
        );

    let body = if props.is_expanded || props.is_collapsing {
        let mut rows: Vec<AnyElement> = Vec::with_capacity(props.visible_items.len() + 1);
        if show_batch_btn && props.compact {
            let sid = props.step.id.clone();
            rows.push(
                div()
                    .px_4()
                    .py_2p5()
                    .bg(Palette::surface())
                    .border_b_1()
                    .border_color(Palette::border())
                    .child(
                        Button::new(SharedString::from(format!("inst-step-compact-{sid}")))
                            .primary()
                            .label(format!("Instalar paso ({})", props.pending_in_step))
                            .icon(IconName::Download)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                on_install_step(this, sid.clone(), cx);
                            })),
                    )
                    .into_any_element(),
            );
        }
        if props.step.id == "runtimes" {
            let vc_ids: Vec<String> = props
                .visible_items
                .iter()
                .filter(|it| it.id.starts_with("vcredist-"))
                .map(|it| it.id.clone())
                .collect();
            let dotnet_ids: Vec<String> = props
                .visible_items
                .iter()
                .filter(|it| it.id.starts_with("dotnet-") || it.id.starts_with("aspnet-"))
                .map(|it| it.id.clone())
                .collect();
            if !vc_ids.is_empty() || !dotnet_ids.is_empty() {
                let mut quick_btns: Vec<AnyElement> = Vec::new();
                if !vc_ids.is_empty() {
                    let all_vc = vc_ids.iter().all(|id| props.selected_apps.contains(id));
                    let vc_count = vc_ids.len();
                    let btn = Button::new("quick-sel-vcredist")
                        .label(format!("VC++ Redist ({vc_count})"))
                        .icon(if all_vc {
                            IconName::Check
                        } else {
                            IconName::Blocks
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_toggle_select_group(this, vc_ids.clone(), cx);
                        }));
                    quick_btns.push(
                        if all_vc { btn.primary() } else { btn.outline() }.into_any_element(),
                    );
                }
                if !dotnet_ids.is_empty() {
                    let all_dn = dotnet_ids.iter().all(|id| props.selected_apps.contains(id));
                    let dn_count = dotnet_ids.len();
                    let btn = Button::new("quick-sel-dotnet")
                        .label(format!(".NET / ASP.NET ({dn_count})"))
                        .icon(if all_dn {
                            IconName::Check
                        } else {
                            IconName::Blocks
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_toggle_select_group(this, dotnet_ids.clone(), cx);
                        }));
                    quick_btns.push(
                        if all_dn { btn.primary() } else { btn.outline() }.into_any_element(),
                    );
                }
                rows.push(
                    div()
                        .px_4()
                        .py_2()
                        .bg(Palette::surface())
                        .border_b_1()
                        .border_color(Palette::border())
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_xs()
                                .text_color(Palette::text_subtle())
                                .child("Selección rápida:"),
                        )
                        .children(quick_btns)
                        .into_any_element(),
                );
            }
        }
        let items_len = props.visible_items.len();
        for (item_idx, item) in props.visible_items.iter().enumerate() {
            let status = props
                .statuses
                .get(&item.id)
                .cloned()
                .unwrap_or(InstallStatus::Idle);
            let is_selected = props.selected_apps.contains(&item.id);
            rows.push(render_item_row(
                &props.step.id,
                item,
                &status,
                is_selected,
                props.compact,
                item_idx + 1 == items_len,
                props.gpu,
                cx,
                on_install_item,
                on_open_url,
                on_toggle_select_app,
            ));
        }

        let est_h = (rows.len() as f32 * 96.0 + 60.0).max(220.0);
        let body_inner = div()
            .id(SharedString::from(format!("body-wrap-{}", props.step.id)))
            .border_t_1()
            .border_color(Palette::border())
            .bg(Palette::row_bg())
            .flex()
            .flex_col()
            .children(rows);

        Some(if props.is_collapsing {
            body_inner.with_animation(
                SharedString::from(format!("body-close-{}-{}", props.step.id, props.expand_epoch)),
                Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
                move |el, delta| {
                    let remain = (1.0 - delta).clamp(0.0, 1.0);
                    el.opacity(remain)
                        .max_h(px((remain * est_h).max(0.0)))
                        .overflow_hidden()
                },
            )
        } else {
            body_inner.with_animation(
                SharedString::from(format!("body-{}-{}", props.step.id, props.expand_epoch)),
                Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint()),
                move |el, delta| {
                    let base = el.opacity(delta).mt(px((1.0 - delta) * 6.0));
                    if delta < 0.99 {
                        base.max_h(px((delta * est_h).max(0.0))).overflow_hidden()
                    } else {
                        base
                    }
                },
            )
        })
    } else {
        None
    };

    let card = div()
        .flex_1()
        .min_w_0()
        .mb(if props.is_last { px(0.0) } else { px(10.0) })
        .rounded(px(2.0))
        .overflow_hidden()
        .bg(card_bg)
        .border_1()
        .border_color(card_border)
        .hover(|s| {
            if props.is_current {
                s
            } else {
                s.border_color(Palette::border_hover())
            }
        })
        .flex()
        .flex_col()
        .child(step_header)
        .when_some(body, |this, b| this.child(b));

    let duration_ms = 260 + (props.index.min(8) as u64) * 40;
    let delay = (props.index.min(8) as f32) * 0.05;

    div()
        .w_full()
        .flex()
        .flex_row()
        .gap_2p5()
        .child(rail)
        .child(card)
        .with_animation(
            SharedString::from(format!("step-in-{}-{}", props.step.id, props.anim_epoch)),
            Animation::new(Duration::from_millis(duration_ms)).with_easing(ease_out_quint()),
            move |el, delta| {
                let t = ((delta - delay) / (1.0 - delay).max(0.01)).clamp(0.0, 1.0);
                el.opacity(t).mt(px((1.0 - t) * 14.0))
            },
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_item_row<V: 'static>(
    step_id: &str,
    item: &Item,
    status: &InstallStatus,
    is_selected: bool,
    compact: bool,
    is_last_row: bool,
    gpu: GpuVendor,
    cx: &mut Context<V>,
    on_install_item: impl Fn(&mut V, String, &mut Window, &mut Context<V>) + Copy + 'static,
    on_open_url: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_toggle_select_app: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
) -> AnyElement {
    let item_id = item.id.clone();
    let item_id_sel = item.id.clone();
    let repo_url = item.repo_url.clone();
    let primary_link = item.primary_link().map(str::to_string);
    let is_installable = item.is_installable();
    let is_busy = matches!(status, InstallStatus::Installing | InstallStatus::Queued);
    let is_installed = matches!(status, InstallStatus::Installed);
    let detected_gpu = item.is_detected_gpu(gpu);

    let status_pill = match status {
        InstallStatus::Idle => None,
        InstallStatus::Queued => Some(
            div()
                .px_1p5()
                .py_0p5()
                .rounded(px(2.0))
                .border_1()
                .border_color(Palette::border())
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
                .px_1p5()
                .py_0p5()
                .rounded(px(2.0))
                .border_1()
                .border_color(Palette::accent())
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
                .px_1p5()
                .py_0p5()
                .rounded(px(2.0))
                .border_1()
                .border_color(Palette::border_success())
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
                .px_1p5()
                .py_0p5()
                .rounded(px(2.0))
                .border_1()
                .border_color(Palette::danger())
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
                .child(msg.clone()),
        ),
        _ => None,
    };

    let badge_color = item
        .accent_color
        .as_deref()
        .and_then(parse_hex_color)
        .unwrap_or_else(Palette::text_muted);
    let mut badge_bg = badge_color;
    badge_bg.a = 0.12;
    let mut badge_border = badge_color;
    badge_border.a = 0.28;
    let app_shadow = vec![BoxShadow {
        color: hsla(0.0, 0.0, 0.0, 0.45),
        offset: point(px(0.0), px(3.0)),
        blur_radius: px(8.0),
        spread_radius: px(0.0),
        inset: false,
    }];

    let icon_badge = if let Some(real_icon) = icons::get_app_icon(&item.id) {
        div()
            .size(px(36.0))
            .flex_shrink_0()
            .rounded(px(3.0))
            .bg(Palette::surface())
            .border_1()
            .border_color(Palette::border_strong())
            .shadow(app_shadow)
            .flex()
            .items_center()
            .justify_center()
            .child(img(real_icon).size(px(24.0)).rounded(px(2.0)))
    } else {
        div()
            .size(px(36.0))
            .flex_shrink_0()
            .rounded(px(3.0))
            .bg(badge_bg)
            .border_1()
            .border_color(badge_border)
            .shadow(app_shadow)
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(item_icon(item.icon.as_deref(), step_id)).text_color(badge_color))
    };

    let info = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(Palette::text())
                        .child(item.name.clone()),
                )
                .when(item.open_source, |this| {
                    this.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded(px(2.0))
                            .border_1()
                            .border_color(Palette::border_success())
                            .bg(Palette::success_soft())
                            .text_xs()
                            .text_color(Palette::success())
                            .child("Open source"),
                    )
                })
                .when(detected_gpu, |this| {
                    this.child(
                        div()
                            .px_1p5()
                            .py_0p5()
                            .rounded(px(2.0))
                            .border_1()
                            .border_color(Palette::accent())
                            .bg(Palette::accent_soft())
                            .text_xs()
                            .text_color(Palette::accent())
                            .child("Detectada en tu PC"),
                    )
                })
                .when_some(status_pill, |this, p| this.child(p)),
        )
        .child(
            div()
                .text_sm()
                .text_color(Palette::text_muted())
                .child(item.description.clone()),
        )
        .when_some(error_hint, |this, e| this.child(e));

    let has_confirm = item.needs_confirmation().is_some();
    let action_btn = if is_installable {
        let label = if matches!(status, InstallStatus::Installing) {
            "Instalando..."
        } else if matches!(status, InstallStatus::Queued) {
            "En cola"
        } else if is_installed {
            "Reinstalar"
        } else {
            "Instalar"
        };
        let btn = Button::new(SharedString::from(format!("inst-{item_id}")))
            .primary()
            .label(label)
            .icon(if is_installed {
                IconName::Check
            } else if has_confirm {
                IconName::TriangleAlert
            } else {
                IconName::Download
            })
            .disabled(is_busy)
            .loading(matches!(status, InstallStatus::Installing))
            .on_click(cx.listener(move |this, _, window, cx| {
                on_install_item(this, item_id.clone(), window, cx);
            }));
        if has_confirm {
            btn.tooltip("Requiere confirmación antes de instalar")
                .into_any_element()
        } else {
            btn.into_any_element()
        }
    } else if let Some(url) = primary_link {
        if is_installed {
            Button::new(SharedString::from(format!("dl-{item_id}")))
                .ghost()
                .label("Instalado")
                .icon(IconName::Check)
                .tooltip("Ya instalado · clic para abrir la página de descargas")
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_open_url(this, url.clone(), cx);
                }))
                .into_any_element()
        } else {
            Button::new(SharedString::from(format!("dl-{item_id}")))
                .primary()
                .label("Descargar")
                .icon(IconName::ArrowDownToLine)
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_open_url(this, url.clone(), cx);
                }))
                .into_any_element()
        }
    } else {
        Button::new(SharedString::from(format!("none-{item_id}")))
            .ghost()
            .label("No disponible")
            .disabled(true)
            .into_any_element()
    };

    let actions = div()
        .flex()
        .items_center()
        .gap_1p5()
        .flex_shrink_0()
        .when_some(repo_url, |this, url| {
            this.child(
                Button::new(SharedString::from(format!("repo-{}", item.id)))
                    .ghost()
                    .icon(IconName::ExternalLink)
                    .tooltip("Abrir repositorio")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_open_url(this, url.clone(), cx);
                    })),
            )
        })
        .child(action_btn);

    let row = div()
        .px_4()
        .py_3()
        .bg(if is_selected {
            Palette::surface_current()
        } else {
            Palette::row_bg()
        })
        .hover(|s| s.bg(Palette::row_hover()))
        .when(!is_last_row, |d| {
            d.border_b_1().border_color(Palette::border())
        })
        .flex();

    let row = if compact {
        row.flex_col().gap_2p5().items_start()
    } else {
        row.flex_row().gap_4().items_center().justify_between()
    };

    row.child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_start()
            .gap_3()
            .child(
                div()
                    .pt(px(9.0))
                    .flex_shrink_0()
                    .child(
                        Checkbox::new(SharedString::from(format!("sel-app-{}", item.id)))
                            .checked(is_selected)
                            .disabled(is_busy)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                on_toggle_select_app(this, item_id_sel.clone(), cx);
                            })),
                    ),
            )
            .child(icon_badge)
            .child(info),
    )
    .child(actions)
    .into_any_element()
}
