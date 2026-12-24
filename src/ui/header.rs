use super::theme::Palette;
use crate::updater::AvailableUpdate;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, Entity, FontWeight, Image, InteractiveElement,
    IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    assets::IconName,
    component::{
        Disableable, Icon,
        button::{Button, ButtonVariants},
        input::{Input, InputState},
        popover::Popover,
        spinner::Spinner,
    },
    div, ease_in_out, ease_out_quint, img,
    prelude::FluentBuilder,
    px, relative,
};
use std::sync::Arc;
use std::time::Duration;

pub struct HeaderProps<'a> {
    pub logo: Arc<Image>,
    pub compact: bool,
    pub scanning: bool,
    pub completed_steps: usize,
    pub total_steps: usize,
    pub progress_from: f32,
    pub progress_to: f32,
    pub progress_epoch: u64,
    pub pending_installs: usize,
    pub update: Option<&'a AvailableUpdate>,
    pub updating: bool,
    pub search_input: &'a Entity<InputState>,
    pub category_options: &'a [(String, String)],
    pub active_category: Option<&'a str>,
    pub filter_menu_open: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_header<V: 'static>(
    props: HeaderProps<'_>,
    cx: &mut Context<V>,
    on_open_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_reload_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_install_all: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_apply_update: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_set_filter_open: impl Fn(&mut V, bool, &mut Context<V>) + 'static,
    on_select_category: impl Fn(&mut V, Option<String>, &mut Context<V>) + Copy + 'static,
) -> AnyElement {
    let pad_x = if props.compact { px(14.0) } else { px(28.0) };
    let from = props.progress_from.clamp(0.0, 1.0);
    let to = props.progress_to.clamp(0.0, 1.0);
    let anim_id = SharedString::from(format!("progress-{}", props.progress_epoch));

    let progress_bar_inner = if props.scanning {
        div()
            .relative()
            .w_full()
            .h_full()
            .child(
                div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .w(relative(0.32))
                    .bg(Palette::accent())
                    .with_animation(
                        "scan-indeterminate",
                        Animation::new(Duration::from_millis(1200))
                            .repeat()
                            .with_easing(ease_in_out),
                        |el, delta| {
                            // Desliza suavemente de izquierda (-32%) a derecha (100%)
                            let left = -0.32 + delta * 1.32;
                            el.left(relative(left))
                        },
                    ),
            )
            .into_any_element()
    } else {
        div()
            .h_full()
            .bg(Palette::accent())
            .with_animation(
                anim_id,
                Animation::new(Duration::from_millis(450)).with_easing(ease_out_quint()),
                move |el, delta| {
                    let pct = (from + (to - from) * delta).clamp(0.0, 1.0);
                    el.w(relative(pct))
                },
            )
            .into_any_element()
    };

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

    let active_filter_label = props
        .active_category
        .and_then(|id| {
            props
                .category_options
                .iter()
                .find(|(opt_id, _)| opt_id == id)
                .map(|(_, label)| label.clone())
        })
        .unwrap_or_else(|| {
            if props.compact {
                "Categorías".to_string()
            } else {
                "Todas las categorías".to_string()
            }
        });

    let active_cat_owned = props.active_category.map(str::to_string);
    let options_owned: Vec<(String, String)> = props.category_options.to_vec();
    let entity = cx.entity().clone();
    let entity_for_all = entity.clone();

    let filter_popover = Popover::new("category-filter-popover")
        .open(props.filter_menu_open)
        .on_open_change(move |open, _, cx| {
            let open = *open;
            entity.update(cx, |app, cx| on_set_filter_open(app, open, cx));
        })
        .trigger(
            Button::new("btn-category-filter")
                .outline()
                .icon(IconName::SlidersHorizontal)
                .label(active_filter_label),
        )
        .content(move |_, _, _| {
            let is_all = active_cat_owned.is_none();
            let ent_all = entity_for_all.clone();
            let mut menu_items: Vec<AnyElement> = Vec::with_capacity(options_owned.len() + 1);
            menu_items.push(
                div()
                    .id("filter-opt-all")
                    .px_2p5()
                    .py_1p5()
                    .rounded(px(2.0))
                    .cursor_pointer()
                    .bg(if is_all {
                        Palette::surface_current()
                    } else {
                        Palette::surface()
                    })
                    .hover(|s| s.bg(Palette::surface_hover()))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .text_xs()
                    .text_color(if is_all {
                        Palette::text()
                    } else {
                        Palette::text_muted()
                    })
                    .child("Todas las categorías")
                    .when(is_all, |d| {
                        d.child(Icon::new(IconName::Check).text_color(Palette::accent()))
                    })
                    .on_click(move |_, _, cx| {
                        ent_all.update(cx, |app, cx| on_select_category(app, None, cx));
                    })
                    .into_any_element(),
            );
            for (opt_id, opt_label) in &options_owned {
                let selected = active_cat_owned.as_deref() == Some(opt_id.as_str());
                let id_for_cb = opt_id.clone();
                let ent_item = entity_for_all.clone();
                menu_items.push(
                    div()
                        .id(SharedString::from(format!("filter-opt-{opt_id}")))
                        .px_2p5()
                        .py_1p5()
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(if selected {
                            Palette::surface_current()
                        } else {
                            Palette::surface()
                        })
                        .hover(|s| s.bg(Palette::surface_hover()))
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .text_xs()
                        .text_color(if selected {
                            Palette::text()
                        } else {
                            Palette::text_muted()
                        })
                        .child(opt_label.clone())
                        .when(selected, |d| {
                            d.child(Icon::new(IconName::Check).text_color(Palette::accent()))
                        })
                        .on_click(move |_, _, cx| {
                            ent_item.update(cx, |app, cx| {
                                on_select_category(app, Some(id_for_cb.clone()), cx);
                            });
                        })
                        .into_any_element(),
                );
            }
            div()
                .w(px(280.0))
                .p_1p5()
                .bg(Palette::surface())
                .border_1()
                .border_color(Palette::border_strong())
                .rounded(px(2.0))
                .flex()
                .flex_col()
                .gap_0p5()
                .children(menu_items)
        });

    let search_row = div()
        .w_full()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .rounded(px(2.0))
                .bg(Palette::row_bg())
                .border_1()
                .border_color(Palette::border_strong())
                .child(
                    Input::new(props.search_input)
                        .appearance(false)
                        .cleanable(true)
                        .prefix(Icon::new(IconName::Search).text_color(Palette::text_subtle())),
                ),
        )
        .child(filter_popover)
        .when(props.active_category.is_some(), |this| {
            this.child(
                Button::new("btn-clear-cat-filter")
                    .ghost()
                    .icon(IconName::X)
                    .tooltip("Quitar filtro de categoría")
                    .on_click(cx.listener(move |this, _, _, cx| {
                        on_select_category(this, None, cx);
                    })),
            )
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
                .gap_3()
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
                                        .rounded(px(3.0)),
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
                // Barra de búsqueda en tiempo real y filtro de categorías
                .child(search_row)
                // Fila de progreso / análisis del sistema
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
                                .gap_2()
                                .text_xs()
                                .child(if props.scanning {
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .px_2()
                                        .py_0p5()
                                        .rounded(px(2.0))
                                        .border_1()
                                        .border_color(Palette::border_strong())
                                        .bg(Palette::chip_bg())
                                        .text_color(Palette::text_muted())
                                        .child(Spinner::new().color(Palette::accent()))
                                        .child(if props.compact {
                                            "Analizando sistema..."
                                        } else {
                                            "Analizando el sistema para detectar programas instalados..."
                                        })
                                        .into_any_element()
                                } else {
                                    div()
                                        .text_color(Palette::text_muted())
                                        .child(format!(
                                            "{} de {} pasos completados",
                                            props.completed_steps, props.total_steps
                                        ))
                                        .into_any_element()
                                })
                                .child(
                                    div()
                                        .text_color(Palette::text_subtle())
                                        .child(if props.scanning {
                                            "Escaneando".to_string()
                                        } else {
                                            format!("{}%", (to * 100.0).round() as u32)
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(5.0))
                                .rounded_none()
                                .bg(Palette::chip_bg())
                                .border_1()
                                .border_color(Palette::border())
                                .overflow_hidden()
                                .child(progress_bar_inner),
                        ),
                ),
        )
        .into_any_element()
}
