use super::theme::{Palette, category_icon, category_tint};
use crate::updater::AvailableUpdate;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled,
    assets::IconName,
    component::{
        Icon,
        button::{Button, ButtonVariants},
    },
    div,
    prelude::FluentBuilder,
    px,
};

pub struct SidebarProps<'a> {
    pub categories: &'a [(String, usize)],
    pub total_count: usize,
    pub selected_category: Option<&'a str>,
    pub update: Option<&'a AvailableUpdate>,
    pub updating: bool,
}

pub fn render_sidebar<V: 'static>(
    props: SidebarProps<'_>,
    cx: &mut Context<V>,
    on_select_category: impl Fn(&mut V, Option<String>, &mut Context<V>) + Copy + 'static,
    on_open_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_reload_catalog: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_apply_update: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> AnyElement {
    let all_active = props.selected_category.is_none();

    let mut cat_items: Vec<AnyElement> = Vec::with_capacity(props.categories.len() + 1);
    cat_items.push(
        nav_item(
            "cat-all".into(),
            "Todos".into(),
            IconName::LayoutGrid,
            Palette::accent(),
            props.total_count,
            all_active,
            cx.listener(move |this, _, _, cx| on_select_category(this, None, cx)),
        )
        .into_any_element(),
    );

    for (name, count) in props.categories {
        let active = props
            .selected_category
            .map(|s| s.eq_ignore_ascii_case(name))
            .unwrap_or(false);
        let name_owned = name.clone();
        let id = SharedString::from(format!("cat-{}", name.to_lowercase()));
        cat_items.push(
            nav_item(
                id,
                name.clone().into(),
                category_icon(name),
                category_tint(name),
                *count,
                active,
                cx.listener(move |this, _, _, cx| {
                    on_select_category(this, Some(name_owned.clone()), cx)
                }),
            )
            .into_any_element(),
        );
    }

    let update_banner = props.update.map(|upd| {
        let label = if props.updating {
            "Actualizando...".to_string()
        } else {
            format!("Actualizar a v{}", upd.version)
        };
        div()
            .p_2p5()
            .mb_2()
            .rounded_lg()
            .bg(Palette::accent_soft())
            .border_1()
            .border_color(Palette::border_accent())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(Palette::text())
                    .child(Icon::new(IconName::Sparkles).text_color(Palette::accent()))
                    .child(format!("Nueva versión v{}", upd.version)),
            )
            .child(
                Button::new("btn-update")
                    .primary()
                    .label(label)
                    .icon(IconName::Download)
                    .loading(props.updating)
                    .on_click(cx.listener(move |this, _, _, cx| on_apply_update(this, cx))),
            )
    });

    div()
        .w(px(236.0))
        .h_full()
        .flex_shrink_0()
        .bg(Palette::sidebar())
        .border_r_1()
        .border_color(Palette::border())
        .flex()
        .flex_col()
        .p_3()
        .gap_4()
        // Marca / cabecera
        .child(
            div()
                .px_2()
                .pt_1()
                .pb_2()
                .flex()
                .items_center()
                .gap_2p5()
                .child(
                    div()
                        .size(px(34.0))
                        .rounded_lg()
                        .bg(Palette::accent_soft())
                        .border_1()
                        .border_color(Palette::border_accent())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(Icon::new(IconName::Layers).text_color(Palette::accent())),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_base()
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(Palette::text())
                                .child("SetUpper"),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(Palette::text_subtle())
                                .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                        ),
                ),
        )
        // Navegación de categorías
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .px_2()
                        .pb_1()
                        .text_xs()
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(Palette::text_subtle())
                        .child("CATEGORÍAS"),
                )
                .children(cat_items),
        )
        // Footer: actualización + acciones sobre catalog.json
        .child(
            div()
                .pt_3()
                .border_t_1()
                .border_color(Palette::border())
                .flex()
                .flex_col()
                .gap_1p5()
                .when_some(update_banner, |this, b| this.child(b))
                .child(
                    Button::new("btn-open-catalog")
                        .ghost()
                        .label("Abrir catálogo")
                        .icon(IconName::FolderOpen)
                        .on_click(cx.listener(move |this, _, _, cx| on_open_catalog(this, cx))),
                )
                .child(
                    Button::new("btn-reload-catalog")
                        .ghost()
                        .label("Recargar")
                        .icon(IconName::RefreshCw)
                        .on_click(cx.listener(move |this, _, _, cx| on_reload_catalog(this, cx))),
                ),
        )
        .into_any_element()
}

fn nav_item(
    id: SharedString,
    label: SharedString,
    icon: IconName,
    tint: gpui_kit::Hsla,
    count: usize,
    active: bool,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let bg = if active {
        Palette::accent_soft()
    } else {
        gpui_kit::transparent_black()
    };
    let text_color = if active {
        Palette::text()
    } else {
        Palette::text_muted()
    };
    let border_color = if active {
        Palette::border_accent()
    } else {
        gpui_kit::transparent_black()
    };

    div()
        .id(id)
        .w_full()
        .px_2p5()
        .py_2()
        .rounded_md()
        .bg(bg)
        .border_1()
        .border_color(border_color)
        .cursor_pointer()
        .hover(|s| {
            s.bg(if active {
                Palette::accent_soft()
            } else {
                Palette::surface_hover()
            })
            .text_color(Palette::text())
        })
        .flex()
        .items_center()
        .justify_between()
        .on_click(on_click)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2p5()
                .child(Icon::new(icon).text_color(if active { tint } else { Palette::text_subtle() }))
                .child(
                    div()
                        .text_sm()
                        .font_weight(if active {
                            gpui_kit::FontWeight::MEDIUM
                        } else {
                            gpui_kit::FontWeight::NORMAL
                        })
                        .text_color(text_color)
                        .child(label),
                ),
        )
        .child(
            div()
                .px_1p5()
                .py_0p5()
                .rounded_sm()
                .bg(if active {
                    Palette::surface()
                } else {
                    Palette::chip_bg()
                })
                .text_xs()
                .text_color(if active {
                    Palette::text()
                } else {
                    Palette::text_subtle()
                })
                .child(count.to_string()),
        )
        .into_any_element()
}
