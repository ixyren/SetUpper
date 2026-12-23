use super::theme::{Palette, category_icon, category_tint, category_tint_soft};
use crate::catalog::Program;
use crate::installer::InstallStatus;
use gpui_kit::{
    Animation, AnimationExt, AnyElement, Context, FontWeight, InteractiveElement, IntoElement,
    ParentElement, SharedString, Styled,
    assets::IconName,
    component::{
        Disableable, Icon,
        button::{Button, ButtonVariants},
        spinner::Spinner,
    },
    div, ease_out_quint,
    prelude::FluentBuilder,
    px,
};
use std::time::Duration;

#[allow(clippy::too_many_arguments)]
pub fn render_detail_panel<V: 'static>(
    program: &Program,
    status: &InstallStatus,
    cx: &mut Context<V>,
    on_close: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_open_url: impl Fn(&mut V, String, &mut Context<V>) + Copy + 'static,
    on_install: impl Fn(&mut V, String, &mut Context<V>) + 'static,
) -> AnyElement {
    let prog_id = program.id.clone();
    let repo_url = program.repo_url.clone();
    let homepage = program.homepage.clone();
    let install_cmd = program.install_command();
    let is_busy = matches!(status, InstallStatus::Installing | InstallStatus::Queued);

    let status_block = match status {
        InstallStatus::Idle => None,
        InstallStatus::Queued => Some(("En cola para instalación", Palette::text_muted(), Palette::chip_bg(), false)),
        InstallStatus::Installing => Some(("Instalando mediante winget...", Palette::accent(), Palette::accent_soft(), true)),
        InstallStatus::Installed => Some(("Instalado correctamente", Palette::success(), Palette::success_soft(), false)),
        InstallStatus::Failed(err) => Some((err.as_str(), Palette::danger(), Palette::danger_soft(), false)),
    };

    let panel = div()
        .id(SharedString::from(format!("detail-{}", program.id)))
        .w(px(340.0))
        .h_full()
        .flex_shrink_0()
        .bg(Palette::surface_elevated())
        .border_l_1()
        .border_color(Palette::border())
        .p_5()
        .flex()
        .flex_col()
        .gap_4()
        // Cabecera del panel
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
                        .gap_3()
                        .child(
                            div()
                                .size(px(44.0))
                                .rounded_xl()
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
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(Palette::text())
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
                .child(
                    Button::new("btn-close-detail")
                        .ghost()
                        .icon(IconName::X)
                        .on_click(cx.listener(move |this, _, _, cx| on_close(this, cx))),
                ),
        )
        // Estado
        .when_some(status_block, |this, (text, fg, bg, spinning)| {
            this.child(
                div()
                    .p_3()
                    .rounded_lg()
                    .bg(bg)
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_xs()
                    .text_color(fg)
                    .when(spinning, |d| d.child(Spinner::new().color(fg)))
                    .child(text.to_string()),
            )
        })
        // Descripción
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(section_title("DESCRIPCIÓN"))
                .child(
                    div()
                        .text_sm()
                        .line_height(px(20.0))
                        .text_color(Palette::text_muted())
                        .child(program.description.clone()),
                ),
        )
        // Etiquetas y licencia
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(section_title("ETIQUETAS"))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1p5()
                        .when(program.open_source, |d| {
                            d.child(
                                div()
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(Palette::success_soft())
                                    .text_xs()
                                    .text_color(Palette::success())
                                    .child("Open source"),
                            )
                        })
                        .children(program.tags.iter().map(|t| {
                            div()
                                .px_2()
                                .py_0p5()
                                .rounded_sm()
                                .bg(Palette::chip_bg())
                                .text_xs()
                                .text_color(Palette::text_muted())
                                .child(t.clone())
                        })),
                ),
        )
        // Enlaces
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(section_title("ENLACES"))
                .child(
                    div()
                        .text_xs()
                        .text_color(Palette::text_subtle())
                        .truncate()
                        .child(program.repo_url.clone()),
                )
                .child(
                    Button::new("detail-open-repo")
                        .outline()
                        .label("Abrir repositorio")
                        .icon(IconName::GitBranch)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_open_url(this, repo_url.clone(), cx);
                        })),
                )
                .when_some(homepage, |this, url| {
                    this.child(
                        Button::new("detail-open-home")
                            .ghost()
                            .label("Página web oficial")
                            .icon(IconName::Globe)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                on_open_url(this, url.clone(), cx);
                            })),
                    )
                }),
        )
        // Comando winget
        .child(
            div()
                .flex()
                .flex_col()
                .gap_1p5()
                .child(section_title("INSTALACIÓN (WINGET)"))
                .child(match &install_cmd {
                    Some(cmd) => div()
                        .p_3()
                        .rounded_lg()
                        .bg(Palette::bg())
                        .border_1()
                        .border_color(Palette::border())
                        .text_xs()
                        .text_color(Palette::text_muted())
                        .child(cmd.clone()),
                    None => div()
                        .p_3()
                        .rounded_lg()
                        .bg(Palette::bg())
                        .border_1()
                        .border_color(Palette::border())
                        .text_xs()
                        .text_color(Palette::text_subtle())
                        .child("Sin winget_id configurado. Instala desde el repositorio o añade su ID en catalog.json."),
                }),
        )
        // Botón principal al fondo
        .child(
            div()
                .mt_auto()
                .pt_3()
                .border_t_1()
                .border_color(Palette::border())
                .child(if install_cmd.is_some() {
                    Button::new("detail-install")
                        .primary()
                        .label(if is_busy {
                            "Instalación en curso..."
                        } else {
                            "Instalar con winget"
                        })
                        .icon(IconName::Download)
                        .disabled(is_busy)
                        .loading(matches!(status, InstallStatus::Installing))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            on_install(this, prog_id.clone(), cx);
                        }))
                } else {
                    Button::new("detail-install-disabled")
                        .ghost()
                        .label("Solo repositorio")
                        .icon(IconName::Package)
                        .disabled(true)
                }),
        );

    panel.with_animation(
        SharedString::from(format!("detail-slide-{}", program.id)),
        Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
        |el, delta| el.opacity(delta).mr(px((1.0 - delta) * -40.0)),
    )
    .into_any_element()
}

fn section_title(text: &'static str) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(Palette::text_subtle())
        .child(text)
}
