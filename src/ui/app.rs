use super::{
    card::render_program_card,
    detail::render_detail_panel,
    sidebar::{SidebarProps, render_sidebar},
    theme::Palette,
};
use crate::catalog::{self, Catalog};
use crate::installer::{self, InstallOutcome, InstallStatus};
use crate::updater::{self, AvailableUpdate};
use crate::watcher::CatalogWatcher;
use crate::winshell;
use gpui_kit::{
    AppContext, Context, Entity, FontWeight, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
    assets::IconName,
    component::{
        Disableable, Icon, WindowExt,
        button::{Button, ButtonVariants},
        input::{Input, InputEvent, InputState},
        notification::Notification,
        scroll::ScrollableElement,
    },
    div,
    prelude::FluentBuilder,
    px,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::time::Duration;

pub struct SetUpperApp {
    catalog: Catalog,
    catalog_path: PathBuf,
    catalog_warning: Option<String>,
    selected_category: Option<String>,
    search_input: Entity<InputState>,
    search_query: String,
    selected_ids: HashSet<String>,
    statuses: HashMap<String, InstallStatus>,
    install_queue: VecDeque<String>,
    installing_active: bool,
    detail_program_id: Option<String>,
    anim_epoch: u64,
    available_update: Option<AvailableUpdate>,
    updating: bool,
    _watcher: Option<CatalogWatcher>,
    _subscriptions: Vec<Subscription>,
}

impl SetUpperApp {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let loaded = catalog::load_catalog();
        let search_input = cx.new(|cx| InputState::new(window, cx));
        search_input.update(cx, |state, cx| {
            state.set_placeholder("Buscar programa, etiqueta o winget ID...", window, cx);
        });

        let sub = cx.subscribe(&search_input, |this, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let value = state.read(cx).value().to_string();
                if value != this.search_query {
                    this.search_query = value;
                    this.anim_epoch = this.anim_epoch.wrapping_add(1);
                    cx.notify();
                }
            }
        });

        let watcher = match CatalogWatcher::watch(&loaded.path) {
            Ok(w) => Some(w),
            Err(e) => {
                log::warn!("No se pudo iniciar el observador de catálogo: {e:#}");
                None
            }
        };

        let app = Self {
            catalog: loaded.catalog,
            catalog_path: loaded.path,
            catalog_warning: loaded.warning,
            selected_category: None,
            search_input,
            search_query: String::new(),
            selected_ids: HashSet::new(),
            statuses: HashMap::new(),
            install_queue: VecDeque::new(),
            installing_active: false,
            detail_program_id: None,
            anim_epoch: 1,
            available_update: None,
            updating: false,
            _watcher: watcher,
            _subscriptions: vec![sub],
        };

        if let Some(warn) = app.catalog_warning.clone() {
            window.push_notification(Notification::warning(warn).title("Aviso de catálogo"), cx);
        }

        app.spawn_watcher_poll(cx);
        app.spawn_update_check(cx);
        app
    }

    fn spawn_watcher_poll(&self, cx: &mut Context<Self>) {
        if self._watcher.is_none() {
            return;
        }
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(350))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        let mut changed = false;
                        if let Some(w) = &app._watcher {
                            while w.rx.try_recv().is_ok() {
                                changed = true;
                            }
                        }
                        if changed {
                            app.reload_catalog_internal(cx);
                        }
                    })
                    .is_ok();
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn spawn_update_check(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async { updater::check_for_updates() })
                .await;
            if let Some(update) = result {
                let _ = this.update(cx, |app, cx| {
                    app.available_update = Some(update);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn reload_catalog_internal(&mut self, cx: &mut Context<Self>) {
        let loaded = catalog::load_catalog();
        self.catalog = loaded.catalog;
        self.catalog_path = loaded.path;
        self.catalog_warning = loaded.warning;
        self.anim_epoch = self.anim_epoch.wrapping_add(1);
        // Limpiar selección de IDs que ya no existan
        let valid: HashSet<&str> = self.catalog.programs.iter().map(|p| p.id.as_str()).collect();
        self.selected_ids.retain(|id| valid.contains(id.as_str()));
        if let Some(det) = &self.detail_program_id
            && !valid.contains(det.as_str())
        {
            self.detail_program_id = None;
        }
        cx.notify();
    }

    fn select_category(&mut self, cat: Option<String>, cx: &mut Context<Self>) {
        if self.selected_category != cat {
            self.selected_category = cat;
            self.anim_epoch = self.anim_epoch.wrapping_add(1);
            cx.notify();
        }
    }

    fn toggle_select(&mut self, id: String, cx: &mut Context<Self>) {
        if !self.selected_ids.remove(&id) {
            self.selected_ids.insert(id);
        }
        cx.notify();
    }

    fn open_detail(&mut self, id: String, cx: &mut Context<Self>) {
        if self.detail_program_id.as_deref() == Some(id.as_str()) {
            self.detail_program_id = None;
        } else {
            self.detail_program_id = Some(id);
        }
        cx.notify();
    }

    fn close_detail(&mut self, cx: &mut Context<Self>) {
        self.detail_program_id = None;
        cx.notify();
    }

    fn open_url(&mut self, url: String, _cx: &mut Context<Self>) {
        if let Err(e) = winshell::open_url(&url) {
            log::error!("Error abriendo enlace {url}: {e:#}");
        }
    }

    fn open_catalog_file(&mut self, _cx: &mut Context<Self>) {
        if let Err(e) = winshell::open_path(&self.catalog_path) {
            log::error!("Error abriendo catálogo: {e:#}");
        }
    }

    fn reload_catalog_action(&mut self, cx: &mut Context<Self>) {
        self.reload_catalog_internal(cx);
    }

    fn enqueue_install(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(prog) = self.catalog.programs.iter().find(|p| p.id == id) else {
            return;
        };
        if prog.winget_id.is_none() {
            return;
        }
        if matches!(
            self.statuses.get(&id),
            Some(InstallStatus::Installing | InstallStatus::Queued)
        ) {
            return;
        }
        self.statuses.insert(id.clone(), InstallStatus::Queued);
        self.install_queue.push_back(id);
        self.process_next_install(cx);
        cx.notify();
    }

    fn install_selected(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.selected_ids.drain().collect();
        for id in ids {
            self.enqueue_install(id, cx);
        }
    }

    fn process_next_install(&mut self, cx: &mut Context<Self>) {
        if self.installing_active {
            return;
        }
        let Some(next_id) = self.install_queue.pop_front() else {
            return;
        };
        let Some(winget_id) = self
            .catalog
            .programs
            .iter()
            .find(|p| p.id == next_id)
            .and_then(|p| p.winget_id.clone())
        else {
            self.process_next_install(cx);
            return;
        };

        self.installing_active = true;
        self.statuses
            .insert(next_id.clone(), InstallStatus::Installing);
        cx.notify();

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move { installer::install_with_winget(&winget_id) })
                .await;

            let _ = this.update(cx, |app, cx| {
                let status = match outcome {
                    InstallOutcome::Success => InstallStatus::Installed,
                    InstallOutcome::Failed(msg) => InstallStatus::Failed(msg),
                };
                app.statuses.insert(next_id, status);
                app.installing_active = false;
                app.process_next_install(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn apply_update(&mut self, cx: &mut Context<Self>) {
        if self.updating {
            return;
        }
        let Some(upd) = self.available_update.clone() else {
            return;
        };
        self.updating = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { updater::download_and_restart(upd) })
                .await;
            if let Err(e) = res {
                log::error!("Error aplicando actualización: {e}");
                let _ = this.update(cx, |app, cx| {
                    app.updating = false;
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

impl Render for SetUpperApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let categories = self.catalog.category_counts();
        let total_count = self.catalog.programs.len();
        let filtered = self
            .catalog
            .filter(self.selected_category.as_deref(), &self.search_query);
        let result_count = filtered.len();
        let selected_count = self.selected_ids.len();

        let header_title = self
            .selected_category
            .clone()
            .unwrap_or_else(|| "Todos los programas".to_string());

        let cards: Vec<_> = filtered
            .iter()
            .enumerate()
            .map(|(idx, prog)| {
                let status = self
                    .statuses
                    .get(&prog.id)
                    .cloned()
                    .unwrap_or(InstallStatus::Idle);
                let is_sel = self.selected_ids.contains(&prog.id);
                let is_det = self.detail_program_id.as_deref() == Some(prog.id.as_str());
                render_program_card(
                    prog,
                    idx,
                    self.anim_epoch,
                    is_sel,
                    &status,
                    is_det,
                    cx,
                    Self::toggle_select,
                    Self::open_detail,
                    Self::open_url,
                    Self::enqueue_install,
                )
            })
            .collect();

        let detail_panel = self.detail_program_id.as_ref().and_then(|id| {
            self.catalog.programs.iter().find(|p| &p.id == id).map(|p| {
                let status = self
                    .statuses
                    .get(&p.id)
                    .cloned()
                    .unwrap_or(InstallStatus::Idle);
                render_detail_panel(
                    p,
                    &status,
                    cx,
                    Self::close_detail,
                    Self::open_url,
                    Self::enqueue_install,
                )
            })
        });

        let sidebar = render_sidebar(
            SidebarProps {
                categories: &categories,
                total_count,
                selected_category: self.selected_category.as_deref(),
                update: self.available_update.as_ref(),
                updating: self.updating,
            },
            cx,
            Self::select_category,
            Self::open_catalog_file,
            Self::reload_catalog_action,
            Self::apply_update,
        );

        let installed_count = self
            .statuses
            .values()
            .filter(|s| matches!(s, InstallStatus::Installed))
            .count();
        let queue_len = self.install_queue.len() + usize::from(self.installing_active);

        div()
            .size_full()
            .bg(Palette::bg())
            .text_color(Palette::text())
            .flex()
            .flex_row()
            .overflow_hidden()
            .child(sidebar)
            // Área principal
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    // Cabecera superior
                    .child(
                        div()
                            .px_6()
                            .py_4()
                            .border_b_1()
                            .border_color(Palette::border())
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_4()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(Palette::text())
                                            .child(header_title),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(Palette::text_subtle())
                                            .child(format!(
                                                "{result_count} {}",
                                                if result_count == 1 {
                                                    "programa"
                                                } else {
                                                    "programas"
                                                }
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2p5()
                                    .child(
                                        div().w(px(280.0)).child(
                                            Input::new(&self.search_input)
                                                .prefix(
                                                    Icon::new(IconName::Search)
                                                        .text_color(Palette::text_subtle()),
                                                )
                                                .cleanable(true),
                                        ),
                                    )
                                    .child(
                                        Button::new("btn-install-selected")
                                            .primary()
                                            .label(if selected_count > 0 {
                                                format!("Instalar ({selected_count})")
                                            } else {
                                                "Instalar seleccionados".to_string()
                                            })
                                            .icon(IconName::Download)
                                            .disabled(selected_count == 0)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.install_selected(cx);
                                            })),
                                    ),
                            ),
                    )
                    // Banner de aviso si catalog.json tuvo errores
                    .when_some(self.catalog_warning.clone(), |this, warn| {
                        this.child(
                            div()
                                .mx_6()
                                .mt_4()
                                .px_3p5()
                                .py_2p5()
                                .rounded_lg()
                                .bg(Palette::warning_soft())
                                .border_1()
                                .border_color(Palette::warning())
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_xs()
                                .text_color(Palette::warning())
                                .child(
                                    Icon::new(IconName::TriangleAlert)
                                        .text_color(Palette::warning()),
                                )
                                .child(warn),
                        )
                    })
                    // Cuadrícula de tarjetas con scroll
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scrollbar()
                            .p_6()
                            .child(if cards.is_empty() {
                                div()
                                    .w_full()
                                    .py_16()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .justify_center()
                                    .gap_2()
                                    .child(
                                        Icon::new(IconName::Search)
                                            .text_color(Palette::text_subtle()),
                                    )
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(Palette::text_muted())
                                            .child("No hay programas que coincidan con el filtro."),
                                    )
                            } else {
                                div().flex().flex_wrap().gap_4().children(cards)
                            }),
                    )
                    // Barra de estado inferior
                    .child(
                        div()
                            .h(px(30.0))
                            .px_6()
                            .border_t_1()
                            .border_color(Palette::border())
                            .bg(Palette::sidebar())
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_xs()
                            .text_color(Palette::text_subtle())
                            .child(
                                div()
                                    .truncate()
                                    .child(format!("Catálogo: {}", self.catalog_path.display())),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_4()
                                    .when(queue_len > 0, |d| {
                                        d.child(
                                            div()
                                                .text_color(Palette::accent())
                                                .child(format!("En progreso: {queue_len}")),
                                        )
                                    })
                                    .when(installed_count > 0, |d| {
                                        d.child(
                                            div()
                                                .text_color(Palette::success())
                                                .child(format!("Instalados: {installed_count}")),
                                        )
                                    }),
                            ),
                    ),
            )
            // Panel lateral de detalle animado
            .when_some(detail_panel, |this, panel| this.child(panel))
    }
}
