use super::theme::Palette;
use crate::tweaks::{BLOATWARE_APPS, PowerPlanKind, TweakSnapshot};
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window,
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
use std::collections::HashSet;
use std::time::Duration;

const TIMEOUT_OPTIONS: &[(u32, &str)] = &[
    (0, "Nunca"),
    (10, "10 min"),
    (15, "15 min"),
    (30, "30 min"),
    (60, "60 min"),
    (120, "120 min"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TweakOption {
    HighPerformance,
    DisableHibernation,
    DisableSleepAndMonitor,
    DisableMouseAccel,
    DisableTelemetry,
    DisableDefender,
}

pub const ALL_TWEAK_OPTIONS: &[TweakOption] = &[
    TweakOption::HighPerformance,
    TweakOption::DisableHibernation,
    TweakOption::DisableSleepAndMonitor,
    TweakOption::DisableMouseAccel,
    TweakOption::DisableTelemetry,
    TweakOption::DisableDefender,
];

impl TweakOption {
    pub fn label(&self) -> &'static str {
        match self {
            TweakOption::HighPerformance => "Alto rendimiento",
            TweakOption::DisableHibernation => "Desactivar hibernación",
            TweakOption::DisableSleepAndMonitor => "Nunca suspender / pantalla",
            TweakOption::DisableMouseAccel => "Sin aceleración ratón",
            TweakOption::DisableTelemetry => "Desactivar telemetría",
            TweakOption::DisableDefender => "Desactivar Windows Defender",
        }
    }
}

pub struct TweaksViewProps<'a> {
    pub snapshot: &'a TweakSnapshot,
    pub selected_bloatware: &'a HashSet<String>,
    pub selected_tweaks: &'a HashSet<TweakOption>,
    pub busy: bool,
    pub busy_label: Option<&'a str>,
    pub is_expanded: bool,
    pub is_collapsing: bool,
    pub is_last: bool,
    pub compact: bool,
    pub anim_epoch: u64,
    pub expand_epoch: u64,
    pub search_query: &'a str,
}

#[derive(Clone)]
pub struct TweaksCallbacks<
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14,
> {
    pub on_toggle_expand: F1,
    pub on_set_power_plan: F2,
    pub on_set_hibernation: F3,
    pub on_set_standby_timeout: F4,
    pub on_set_monitor_timeout: F5,
    pub on_set_mouse_accel: F6,
    pub on_set_telemetry: F7,
    pub on_set_defender: F14,
    pub on_toggle_bloatware: F8,
    pub on_select_all_bloatware: F9,
    pub on_clear_bloatware: F10,
    pub on_remove_bloatware: F11,
    pub on_toggle_select_tweak: F12,
    pub on_toggle_select_all_tweaks: F13,
}

fn matches_query(q: &str, haystack: &[&str]) -> bool {
    if q.is_empty() {
        return true;
    }
    haystack
        .iter()
        .any(|s| s.to_ascii_lowercase().contains(q))
}

pub fn tweaks_matches_search(query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return true;
    }
    let static_terms = [
        "tweaks",
        "optimizacion",
        "optimización",
        "windows",
        "plan de energia",
        "plan de energía",
        "alto rendimiento",
        "equilibrado",
        "hibernacion",
        "hibernación",
        "suspension",
        "suspensión",
        "pantalla",
        "monitor",
        "aceleracion",
        "aceleración",
        "raton",
        "ratón",
        "mouse",
        "telemetria",
        "telemetría",
        "defender",
        "windows defender",
        "antivirus",
        "proteccion",
        "protección",
        "seguridad",
        "bloatware",
        "desinstalar",
        "diagtrack",
    ];
    if static_terms.iter().any(|t| t.contains(&q)) {
        return true;
    }
    BLOATWARE_APPS.iter().any(|app| {
        app.name.to_ascii_lowercase().contains(&q)
            || app.description.to_ascii_lowercase().contains(&q)
            || app.package_pattern.to_ascii_lowercase().contains(&q)
    })
}

fn status_badge(label: impl Into<SharedString>, active: bool) -> AnyElement {
    let (bg, border, fg) = if active {
        (
            Palette::success_soft(),
            Palette::border_success(),
            Palette::success(),
        )
    } else {
        (Palette::chip_bg(), Palette::border(), Palette::text_muted())
    };
    div()
        .px_1p5()
        .py_0p5()
        .rounded(px(2.0))
        .border_1()
        .border_color(border)
        .bg(bg)
        .text_xs()
        .text_color(fg)
        .child(label.into())
        .into_any_element()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn render_tweaks_section<V, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14>(
    props: TweaksViewProps<'_>,
    cx: &mut Context<V>,
    cb: TweaksCallbacks<F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14>,
) -> AnyElement
where
    V: 'static,
    F1: Fn(&mut V, &mut Context<V>) + 'static,
    F2: Fn(&mut V, bool, &mut Context<V>) + Copy + 'static,
    F3: Fn(&mut V, bool, &mut Context<V>) + Copy + 'static,
    F4: Fn(&mut V, u32, &mut Context<V>) + Copy + 'static,
    F5: Fn(&mut V, u32, &mut Context<V>) + Copy + 'static,
    F6: Fn(&mut V, bool, &mut Context<V>) + Copy + 'static,
    F7: Fn(&mut V, bool, &mut Context<V>) + Copy + 'static,
    F8: Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    F9: Fn(&mut V, &mut Context<V>) + Copy + 'static,
    F10: Fn(&mut V, &mut Context<V>) + Copy + 'static,
    F11: Fn(&mut V, &mut Window, &mut Context<V>) + Copy + 'static,
    F12: Fn(&mut V, TweakOption, &mut Context<V>) + Copy + 'static,
    F13: Fn(&mut V, &mut Context<V>) + Copy + 'static,
    F14: Fn(&mut V, bool, &mut Context<V>) + Copy + 'static,
{
    let q = props.search_query.trim().to_ascii_lowercase();
    let applied = props.snapshot.applied_count();
    let total = TweakSnapshot::TOTAL_BASE_TWEAKS;
    let is_completed = applied == total;

    let rail = if is_completed {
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

    let chevron = if props.is_expanded {
        IconName::ChevronDown
    } else {
        IconName::ChevronRight
    };

    let selected_tweaks_count = ALL_TWEAK_OPTIONS
        .iter()
        .filter(|o| props.selected_tweaks.contains(o))
        .count();
    let all_tweaks_selected = selected_tweaks_count == ALL_TWEAK_OPTIONS.len();
    let some_tweaks_selected = selected_tweaks_count > 0 && !all_tweaks_selected;
    let on_sel_all_tweaks = cb.on_toggle_select_all_tweaks;

    let on_toggle = cb.on_toggle_expand;
    let header = div()
        .id("step-hdr-tweaks")
        .w_full()
        .p_4()
        .cursor_pointer()
        .hover(|s| s.bg(Palette::surface_hover()))
        .flex()
        .items_start()
        .justify_between()
        .gap_3()
        .on_click(cx.listener(move |this, _, _, cx| on_toggle(this, cx)))
        .child(
            div()
                .flex()
                .items_start()
                .gap_3()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .id("sel-step-tweaks-wrap")
                        .pt(px(8.0))
                        .flex_shrink_0()
                        .on_click(|_, _, cx| cx.stop_propagation())
                        .child(
                            Checkbox::new("sel-step-tweaks")
                                .checked(all_tweaks_selected)
                                .indeterminate(some_tweaks_selected)
                                .disabled(props.busy)
                                .tooltip("Seleccionar o quitar todos los tweaks")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    on_sel_all_tweaks(this, cx);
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
                        .border_color(if is_completed {
                            Palette::border_success()
                        } else {
                            Palette::border_strong()
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(IconName::SlidersHorizontal).text_color(if is_completed {
                            Palette::success()
                        } else if props.is_expanded {
                            Palette::text()
                        } else {
                            Palette::text_muted()
                        })),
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
                                        .child("Tweaks y optimización de Windows"),
                                )
                                .child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded(px(2.0))
                                        .border_1()
                                        .border_color(if is_completed {
                                            Palette::border_success()
                                        } else {
                                            Palette::border()
                                        })
                                        .bg(if is_completed {
                                            Palette::success_soft()
                                        } else {
                                            Palette::chip_bg()
                                        })
                                        .text_xs()
                                        .text_color(if is_completed {
                                            Palette::success()
                                        } else {
                                            Palette::text_subtle()
                                        })
                                        .child(format!("{applied}/{total} aplicados")),
                                )
                                .when(props.busy, |this| {
                                    let busy_text = props
                                        .busy_label
                                        .unwrap_or("Aplicando...")
                                        .to_string();
                                    this.child(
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
                                            .child(busy_text),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .text_sm()
                                .text_color(Palette::text_muted())
                                .child(
                                    "Plan de energía, hibernación, tiempos de suspensión y pantalla, aceleración del ratón, telemetría básica, Windows Defender y eliminación selectiva de bloatware.",
                                ),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_shrink_0()
                .child(Icon::new(chevron).text_color(Palette::text_subtle())),
        );

    let body = if props.is_expanded || props.is_collapsing {
        let mut rows: Vec<AnyElement> = Vec::new();
        let show_all_header = q.is_empty()
            || ["tweaks", "optimizacion", "optimización", "windows"]
                .iter()
                .any(|t| t.contains(&q));
        let on_sel_tweak = cb.on_toggle_select_tweak;

        // 1. Plan de energía
        if show_all_header
            || matches_query(
                &q,
                &[
                    "plan de energía",
                    "plan de energia",
                    "alto rendimiento",
                    "equilibrado",
                ],
            )
        {
            let is_high = matches!(
                props.snapshot.active_power_plan,
                Some(PowerPlanKind::HighPerformance)
            );
            let plan_label = props
                .snapshot
                .active_power_plan
                .as_ref()
                .map(PowerPlanKind::label)
                .unwrap_or_else(|| "Desconocido".to_string());
            let is_sel = props.selected_tweaks.contains(&TweakOption::HighPerformance);
            let on_plan = cb.on_set_power_plan;
            rows.push(
                tweak_row(
                    "sel-tweak-plan",
                    is_sel,
                    props.busy,
                    cx.listener(move |this, _, _, cx| {
                        on_sel_tweak(this, TweakOption::HighPerformance, cx);
                    }),
                    IconName::Zap,
                    "Plan de energía: Alto rendimiento",
                    "Evita que Windows reduzca frecuencias de CPU y ahorre energía agresivamente.",
                    status_badge(plan_label, is_high),
                    props.compact,
                    div()
                        .flex()
                        .items_center()
                        .gap_1p5()
                        .when(is_high, |d| {
                            d.child(
                                Button::new("tweak-plan-balanced")
                                    .ghost()
                                    .label("Equilibrado")
                                    .disabled(props.busy)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        on_plan(this, false, cx);
                                    })),
                            )
                        })
                        .child(
                            Button::new("tweak-plan-high")
                                .primary()
                                .label(if is_high { "Activo" } else { "Activar" })
                                .icon(if is_high {
                                    IconName::Check
                                } else {
                                    IconName::Zap
                                })
                                .disabled(props.busy || is_high)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    on_plan(this, true, cx);
                                })),
                        )
                        .into_any_element(),
                ),
            );
        }

        // 2. Hibernación
        if show_all_header || matches_query(&q, &["hibernación", "hibernacion", "hiberfil"]) {
            let hib_off = props.snapshot.hibernation_enabled == Some(false);
            let hib_label = match props.snapshot.hibernation_enabled {
                Some(false) => "Desactivada",
                Some(true) => "Activada",
                None => "Sin datos",
            };
            let is_sel = props
                .selected_tweaks
                .contains(&TweakOption::DisableHibernation);
            let on_hib = cb.on_set_hibernation;
            rows.push(tweak_row(
                "sel-tweak-hib",
                is_sel,
                props.busy,
                cx.listener(move |this, _, _, cx| {
                    on_sel_tweak(this, TweakOption::DisableHibernation, cx);
                }),
                IconName::HardDrive,
                "Hibernación del sistema",
                "Ejecuta powercfg /h off (requiere UAC) para desactivar la hibernación y liberar espacio de hiberfil.sys.",
                status_badge(hib_label, hib_off),
                props.compact,
                Button::new("tweak-hibernation")
                    .primary()
                    .label(if hib_off { "Reactivar" } else { "Desactivar" })
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_hib(this, hib_off, cx);
                    }))
                    .into_any_element(),
            ));
        }

        // 3. Suspensión y apagado de pantalla (CA)
        if show_all_header
            || matches_query(
                &q,
                &[
                    "suspensión",
                    "suspension",
                    "pantalla",
                    "monitor",
                    "apagado",
                    "tiempo",
                ],
            )
        {
            let sleep_cur = props.snapshot.standby_timeout_ac_min;
            let mon_cur = props.snapshot.monitor_timeout_ac_min;
            let is_sel = props
                .selected_tweaks
                .contains(&TweakOption::DisableSleepAndMonitor);
            let on_sleep = cb.on_set_standby_timeout;
            let on_mon = cb.on_set_monitor_timeout;

            let sleep_btns = TIMEOUT_OPTIONS.iter().copied().map(|(mins, label)| {
                let active = sleep_cur == Some(mins);
                let btn = Button::new(SharedString::from(format!("sleep-{mins}")))
                    .label(label)
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_sleep(this, mins, cx);
                    }));
                if active { btn.primary() } else { btn.ghost() }
            });

            let mon_btns = TIMEOUT_OPTIONS.iter().copied().map(|(mins, label)| {
                let active = mon_cur == Some(mins);
                let btn = Button::new(SharedString::from(format!("mon-{mins}")))
                    .label(label)
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_mon(this, mins, cx);
                    }));
                if active { btn.primary() } else { btn.ghost() }
            });

            rows.push(
                div()
                    .px_4()
                    .py_3()
                    .bg(if is_sel {
                        Palette::surface_current()
                    } else {
                        Palette::row_bg()
                    })
                    .border_b_1()
                    .border_color(Palette::border())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap_3()
                            .child(
                                div()
                                    .pt(px(9.0))
                                    .flex_shrink_0()
                                    .child(
                                        Checkbox::new("sel-tweak-sleep")
                                            .checked(is_sel)
                                            .disabled(props.busy)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                on_sel_tweak(
                                                    this,
                                                    TweakOption::DisableSleepAndMonitor,
                                                    cx,
                                                );
                                            })),
                                    ),
                            )
                            .child(icon_box(IconName::Monitor))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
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
                                                    .child("Suspensión y apagado de pantalla (CA)"),
                                            )
                                            .child(status_badge(
                                                format!(
                                                    "Suspensión: {} · Pantalla: {}",
                                                    format_timeout(sleep_cur),
                                                    format_timeout(mon_cur)
                                                ),
                                                sleep_cur == Some(0),
                                            )),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(Palette::text_muted())
                                            .child(
                                                "Configura cuándo se suspende el equipo y cuándo se apaga el monitor estando conectado a corriente.",
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .pl(px(76.0))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .text_xs()
                                            .text_color(Palette::text_subtle())
                                            .child("Suspender tras:"),
                                    )
                                    .children(sleep_btns),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        div()
                                            .w(px(120.0))
                                            .text_xs()
                                            .text_color(Palette::text_subtle())
                                            .child("Apagar pantalla:"),
                                    )
                                    .children(mon_btns),
                            ),
                    )
                    .into_any_element(),
            );
        }

        // 4. Aceleración del ratón
        if show_all_header
            || matches_query(&q, &["aceleración", "aceleracion", "ratón", "raton", "mouse"])
        {
            let accel_off = props.snapshot.mouse_accel_disabled;
            let is_sel = props
                .selected_tweaks
                .contains(&TweakOption::DisableMouseAccel);
            let on_mouse = cb.on_set_mouse_accel;
            rows.push(tweak_row(
                "sel-tweak-mouse",
                is_sel,
                props.busy,
                cx.listener(move |this, _, _, cx| {
                    on_sel_tweak(this, TweakOption::DisableMouseAccel, cx);
                }),
                IconName::Mouse,
                "Aceleración del ratón",
                "Desactiva «Mejorar la precisión del puntero» en HKCU y aplica el cambio al instante con SystemParametersInfoW.",
                status_badge(
                    if accel_off { "Desactivada" } else { "Activada" },
                    accel_off,
                ),
                props.compact,
                Button::new("tweak-mouse-accel")
                    .primary()
                    .label(if accel_off { "Restaurar" } else { "Desactivar" })
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_mouse(this, !accel_off, cx);
                    }))
                    .into_any_element(),
            ));
        }

        // 5. Telemetría básica
        if show_all_header
            || matches_query(&q, &["telemetría", "telemetria", "diagtrack", "privacidad"])
        {
            let tel_off = props.snapshot.telemetry_disabled;
            let is_sel = props
                .selected_tweaks
                .contains(&TweakOption::DisableTelemetry);
            let on_tel = cb.on_set_telemetry;
            rows.push(tweak_row(
                "sel-tweak-telemetry",
                is_sel,
                props.busy,
                cx.listener(move |this, _, _, cx| {
                    on_sel_tweak(this, TweakOption::DisableTelemetry, cx);
                }),
                IconName::Shield,
                "Telemetría básica de Windows",
                "Ajusta AllowTelemetry a 0, deshabilita publicidad por directiva y detiene los servicios DiagTrack y dmwappushservice (requiere UAC).",
                status_badge(
                    if tel_off { "Desactivada" } else { "Predeterminada" },
                    tel_off,
                ),
                props.compact,
                Button::new("tweak-telemetry")
                    .primary()
                    .label(if tel_off { "Restaurar" } else { "Desactivar" })
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_tel(this, !tel_off, cx);
                    }))
                    .into_any_element(),
            ));
        }

        // 6. Windows Defender (protección en tiempo real)
        if show_all_header
            || matches_query(&q, &["defender", "windows defender", "antivirus", "proteccion", "protección", "seguridad"])
        {
            let def_off = props.snapshot.defender_realtime_disabled;
            let is_sel = props.selected_tweaks.contains(&TweakOption::DisableDefender);
            let on_def = cb.on_set_defender;
            rows.push(tweak_row(
                "sel-tweak-defender",
                is_sel,
                props.busy,
                cx.listener(move |this, _, _, cx| {
                    on_sel_tweak(this, TweakOption::DisableDefender, cx);
                }),
                IconName::ShieldOff,
                "Windows Defender (protección en tiempo real)",
                "Desactiva la protección en tiempo real mediante la directiva DisableRealtimeMonitoring y Set-MpPreference (requiere UAC), dejándolo listo para DefenderRemover sin interferencias.",
                status_badge(
                    if def_off { "Desactivada" } else { "Activada" },
                    def_off,
                ),
                props.compact,
                Button::new("tweak-defender-realtime")
                    .primary()
                    .label(if def_off { "Reactivar" } else { "Desactivar" })
                    .disabled(props.busy)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_def(this, !def_off, cx);
                    }))
                    .into_any_element(),
            ));
        }

        // 7. Bloatware selector
        let filtered_bloat: Vec<_> = BLOATWARE_APPS
            .iter()
            .filter(|app| {
                show_all_header
                    || matches_query(&q, &["bloatware", "desinstalar", "appx"])
                    || matches_query(&q, &[app.name, app.description, app.package_pattern])
            })
            .collect();

        if !filtered_bloat.is_empty() {
            let installed_count = BLOATWARE_APPS
                .iter()
                .filter(|a| props.snapshot.installed_bloatware.contains(a.package_pattern))
                .count();
            let selected_count = props.selected_bloatware.len();
            let on_toggle_b = cb.on_toggle_bloatware;
            let on_sel_all = cb.on_select_all_bloatware;
            let on_clear = cb.on_clear_bloatware;
            let on_remove = cb.on_remove_bloatware;

            let mut grid_rows: Vec<AnyElement> = Vec::with_capacity(filtered_bloat.len());
            let total_filtered = filtered_bloat.len();
            for (idx, app) in filtered_bloat.iter().enumerate() {
                let is_installed = props
                    .snapshot
                    .installed_bloatware
                    .contains(app.package_pattern);
                let is_checked = is_installed && props.selected_bloatware.contains(app.package_pattern);
                let pkg = app.package_pattern.to_string();
                let is_last_app = idx + 1 == total_filtered;

                grid_rows.push(
                    div()
                        .px_3()
                        .py_2()
                        .bg(if is_checked {
                            Palette::surface_current()
                        } else {
                            Palette::row_bg()
                        })
                        .hover(|s| s.bg(Palette::row_hover()))
                        .when(!is_last_app, |d| {
                            d.border_b_1().border_color(Palette::border())
                        })
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2p5()
                                .min_w_0()
                                .flex_1()
                                .child(
                                    Checkbox::new(SharedString::from(format!("bloat-{}", app.id)))
                                        .checked(is_checked)
                                        .disabled(!is_installed || props.busy)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if is_installed {
                                                on_toggle_b(this, pkg.clone(), cx);
                                            }
                                        })),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(if is_installed {
                                                    Palette::text()
                                                } else {
                                                    Palette::text_subtle()
                                                })
                                                .child(app.name),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(Palette::text_subtle())
                                                .truncate()
                                                .child(format!(
                                                    "{} · {}",
                                                    app.description, app.package_pattern
                                                )),
                                        ),
                                ),
                        )
                        .child(status_badge(
                            if is_installed {
                                "Instalada"
                            } else {
                                "Eliminada"
                            },
                            !is_installed,
                        ))
                        .into_any_element(),
                );
            }

            rows.push(
                div()
                    .px_4()
                    .py_3()
                    .bg(Palette::row_bg())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex()
                                    .items_start()
                                    .gap_3()
                                    .min_w_0()
                                    .child(icon_box(IconName::Package))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap_0p5()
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
                                                            .child("Apps bloatware preinstaladas"),
                                                    )
                                                    .child(status_badge(
                                                        format!("{installed_count} detectadas"),
                                                        installed_count == 0,
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(Palette::text_muted())
                                                    .child(
                                                        "Marca únicamente las aplicaciones que quieras desinstalar del usuario actual mediante Remove-AppxPackage.",
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_1p5()
                                    .child(
                                        Button::new("bloat-select-all")
                                            .ghost()
                                            .label("Seleccionar instaladas")
                                            .disabled(props.busy || installed_count == 0)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                on_sel_all(this, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("bloat-clear")
                                            .ghost()
                                            .label("Limpiar")
                                            .disabled(props.busy || selected_count == 0)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                on_clear(this, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("bloat-remove-selected")
                                            .primary()
                                            .label(format!("Desinstalar ({selected_count})"))
                                            .icon(IconName::TriangleAlert)
                                            .disabled(props.busy || selected_count == 0)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                on_remove(this, window, cx);
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .border_1()
                            .border_color(Palette::border())
                            .rounded(px(2.0))
                            .overflow_hidden()
                            .flex()
                            .flex_col()
                            .children(grid_rows),
                    )
                    .into_any_element(),
            );
        }

        let est_h = (rows.len() as f32 * 140.0 + 700.0).max(900.0);
        let body_inner = div()
            .id("body-wrap-tweaks")
            .border_t_1()
            .border_color(Palette::border())
            .bg(Palette::row_bg())
            .flex()
            .flex_col()
            .children(rows);

        Some(if props.is_collapsing {
            body_inner.with_animation(
                SharedString::from(format!("body-tweaks-close-{}", props.expand_epoch)),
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
                SharedString::from(format!("body-tweaks-{}", props.expand_epoch)),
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
        .bg(Palette::surface())
        .border_1()
        .border_color(if is_completed {
            Palette::border_success()
        } else {
            Palette::border()
        })
        .hover(|s| s.border_color(Palette::border_hover()))
        .flex()
        .flex_col()
        .child(header)
        .when_some(body, |this, b| this.child(b));

    div()
        .w_full()
        .flex()
        .flex_row()
        .gap_2p5()
        .child(rail)
        .child(card)
        .with_animation(
            SharedString::from(format!("step-in-tweaks-{}", props.anim_epoch)),
            Animation::new(Duration::from_millis(320)).with_easing(ease_out_quint()),
            |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 12.0)),
        )
        .into_any_element()
}

fn format_timeout(mins: Option<u32>) -> String {
    match mins {
        Some(0) => "Nunca".to_string(),
        Some(m) => format!("{m} min"),
        None => "?".to_string(),
    }
}

fn icon_box(icon: IconName) -> AnyElement {
    div()
        .size(px(36.0))
        .flex_shrink_0()
        .rounded(px(3.0))
        .bg(Palette::surface())
        .border_1()
        .border_color(Palette::border_strong())
        .flex()
        .items_center()
        .justify_center()
        .child(Icon::new(icon).text_color(Palette::text_muted()))
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn tweak_row(
    checkbox_id: &'static str,
    is_selected: bool,
    disabled: bool,
    on_toggle_select: impl Fn(&bool, &mut Window, &mut gpui_kit::App) + 'static,
    icon: IconName,
    title: &str,
    description: &str,
    badge: AnyElement,
    compact: bool,
    action: AnyElement,
) -> AnyElement {
    let row = div()
        .px_4()
        .py_3()
        .bg(if is_selected {
            Palette::surface_current()
        } else {
            Palette::row_bg()
        })
        .hover(|s| s.bg(Palette::row_hover()))
        .border_b_1()
        .border_color(Palette::border())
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
                div().pt(px(9.0)).flex_shrink_0().child(
                    Checkbox::new(checkbox_id)
                        .checked(is_selected)
                        .disabled(disabled)
                        .on_click(on_toggle_select),
                ),
            )
            .child(icon_box(icon))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap_0p5()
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
                                    .child(title.to_string()),
                            )
                            .child(badge),
                    )
                    .child(
                        div()
                            .text_sm()
                            .text_color(Palette::text_muted())
                            .child(description.to_string()),
                    ),
            ),
    )
    .child(div().flex_shrink_0().child(action))
    .into_any_element()
}
