use super::{
    header::{HeaderProps, render_header},
    splash::render_splash,
    step::{StepViewProps, render_step},
    theme::Palette,
};
use crate::catalog::{self, Catalog};
use crate::gpu::{self, GpuVendor};
use crate::installed;
use crate::installer::{self, InstallOutcome, InstallStatus};
use crate::sound;
use crate::updater::{self, AvailableUpdate};
use crate::watcher::CatalogWatcher;
use crate::winshell;
use gpui_kit::{
    Animation, AnimationExt, Context, FontWeight, Image, ImageFormat, InteractiveElement,
    IntoElement, ParentElement, Render, ScrollEvent, ScrollHandle,
    StatefulInteractiveElement, Styled, Window,
    assets::IconName,
    component::{
        Icon, TitleBar, WindowExt,
        button::{Button, ButtonVariants},
        dialog::{DialogAction, DialogClose, DialogFooter},
        notification::Notification,
        scroll::ScrollableElement,
    },
    div, ease_out_quint, img, point,
    prelude::FluentBuilder,
    px,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

const LOGO_SVG: &[u8] = include_bytes!("../../assets/logo.svg");

pub struct SetUpperApp {
    logo: Arc<Image>,
    catalog: Catalog,
    catalog_path: PathBuf,
    catalog_warning: Option<String>,
    gpu: GpuVendor,
    statuses: HashMap<String, InstallStatus>,
    install_queue: VecDeque<String>,
    installing_active: bool,
    batch_had_success: bool,
    expanded: HashSet<String>,
    expand_epochs: HashMap<String, u64>,
    anim_epoch: u64,
    progress_from: f32,
    progress_to: f32,
    progress_epoch: u64,
    available_update: Option<AvailableUpdate>,
    updating: bool,
    booting: bool,
    boot_min_elapsed: bool,
    scan_done: bool,
    scanning: bool,
    sound_enabled: bool,
    scroll_handle: ScrollHandle,
    smooth_scroll_target: f32,
    smooth_scroll_active: bool,
    pending_toasts: Vec<(bool, String, String)>,
    _watcher: Option<CatalogWatcher>,
}

struct StepMetrics {
    installed: usize,
    installable: usize,
    pending: usize,
    is_download_only: bool,
    is_completed: bool,
}

impl SetUpperApp {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let logo = Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO_SVG.to_vec()));
        let loaded = catalog::load_catalog();

        let watcher = match CatalogWatcher::watch(&loaded.path) {
            Ok(w) => Some(w),
            Err(e) => {
                log::warn!("No se pudo iniciar el observador de catálogo: {e:#}");
                None
            }
        };

        let mut app = Self {
            logo,
            catalog: loaded.catalog,
            catalog_path: loaded.path,
            catalog_warning: loaded.warning,
            gpu: GpuVendor::Unknown,
            statuses: HashMap::new(),
            install_queue: VecDeque::new(),
            installing_active: false,
            batch_had_success: false,
            expanded: HashSet::new(),
            expand_epochs: HashMap::new(),
            anim_epoch: 1,
            progress_from: 0.0,
            progress_to: 0.0,
            progress_epoch: 1,
            available_update: None,
            updating: false,
            booting: true,
            boot_min_elapsed: false,
            scan_done: false,
            scanning: true,
            sound_enabled: true,
            scroll_handle: ScrollHandle::new(),
            smooth_scroll_target: 0.0,
            smooth_scroll_active: false,
            pending_toasts: Vec::new(),
            _watcher: watcher,
        };

        if let Some(first) = app.first_incomplete_step_id() {
            app.expanded.insert(first);
        }

        if let Some(warn) = app.catalog_warning.clone() {
            app.pending_toasts
                .push((false, "Catálogo".to_string(), warn));
        }

        app.spawn_boot_timer(cx);
        app.spawn_installed_scan(cx);
        app.spawn_watcher_poll(cx);
        app.spawn_update_check(cx);
        app
    }

    fn spawn_boot_timer(&self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(950))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.boot_min_elapsed = true;
                app.maybe_finish_boot(cx);
            });
        })
        .detach();
    }

    fn maybe_finish_boot(&mut self, cx: &mut Context<Self>) {
        if self.booting && self.boot_min_elapsed && self.scan_done {
            self.booting = false;
            self.anim_epoch = self.anim_epoch.wrapping_add(1);
            self.progress_from = 0.0;
            self.progress_epoch = self.progress_epoch.wrapping_add(1);
            cx.notify();
        }
    }

    fn step_metrics(&self, step_index: usize) -> StepMetrics {
        let step = &self.catalog.steps[step_index];
        let visible = Catalog::visible_items(step, self.gpu);
        let installable_items: Vec<_> = visible.iter().filter(|it| it.is_installable()).collect();
        let installable = installable_items.len();
        let is_download_only = installable == 0;
        let installed = installable_items
            .iter()
            .filter(|it| matches!(self.statuses.get(&it.id), Some(InstallStatus::Installed)))
            .count();
        let pending = installable_items
            .iter()
            .filter(|it| {
                !matches!(
                    self.statuses.get(&it.id),
                    Some(
                        InstallStatus::Installed
                            | InstallStatus::Installing
                            | InstallStatus::Queued
                    )
                )
            })
            .count();
        let is_completed = !is_download_only && installed == installable;
        StepMetrics {
            installed,
            installable,
            pending,
            is_download_only,
            is_completed,
        }
    }

    fn progress_counts(&self) -> (usize, usize) {
        let mut completed = 0usize;
        let mut total = 0usize;
        for idx in 0..self.catalog.steps.len() {
            let m = self.step_metrics(idx);
            if !m.is_download_only {
                total += 1;
                if m.is_completed {
                    completed += 1;
                }
            }
        }
        (completed, total)
    }

    fn update_progress_animation(&mut self) {
        let (completed, total) = self.progress_counts();
        let next = if total == 0 {
            0.0
        } else {
            completed as f32 / total as f32
        };
        if (next - self.progress_to).abs() > f32::EPSILON {
            self.progress_from = self.progress_to;
            self.progress_to = next;
            self.progress_epoch = self.progress_epoch.wrapping_add(1);
        }
    }

    fn first_incomplete_step_id(&self) -> Option<String> {
        for (idx, step) in self.catalog.steps.iter().enumerate() {
            let m = self.step_metrics(idx);
            if !m.is_download_only && !m.is_completed {
                return Some(step.id.clone());
            }
        }
        self.catalog.steps.first().map(|s| s.id.clone())
    }

    fn step_id_for_item(&self, item_id: &str) -> Option<(usize, String)> {
        self.catalog.steps.iter().enumerate().find_map(|(idx, s)| {
            s.items
                .iter()
                .any(|it| it.id == item_id)
                .then(|| (idx, s.id.clone()))
        })
    }

    fn spawn_installed_scan(&mut self, cx: &mut Context<Self>) {
        self.scanning = true;
        let catalog_snapshot = self.catalog.clone();
        let need_gpu = self.gpu == GpuVendor::Unknown;
        cx.spawn(async move |this, cx| {
            let (detected_gpu, found_winget, found_local) = cx
                .background_executor()
                .spawn(async move {
                    let g = if need_gpu {
                        Some(gpu::detect_gpu())
                    } else {
                        None
                    };
                    let wg = installed::detect_installed_winget_ids();
                    let loc = installed::detect_local_installed_ids(&catalog_snapshot);
                    (g, wg, loc)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Some(g) = detected_gpu {
                    app.gpu = g;
                }
                let mut changed = false;
                for step in &app.catalog.steps {
                    for item in &step.items {
                        let matched_winget = item
                            .winget_id
                            .as_deref()
                            .map(|wid| found_winget.contains(&wid.to_ascii_lowercase()))
                            .unwrap_or(false);
                        let matched_local = found_local.contains(&item.id);
                        if (matched_winget || matched_local)
                            && !matches!(
                                app.statuses.get(&item.id),
                                Some(
                                    InstallStatus::Installing
                                        | InstallStatus::Queued
                                        | InstallStatus::Installed
                                )
                            )
                        {
                            app.statuses.insert(item.id.clone(), InstallStatus::Installed);
                            changed = true;
                        }
                    }
                }
                if changed {
                    app.update_progress_animation();
                    if app.expanded.len() == 1
                        && let Some(only) = app.expanded.iter().next().cloned()
                        && let Some(idx) = app.catalog.steps.iter().position(|s| s.id == only)
                        && app.step_metrics(idx).is_completed
                    {
                        app.expanded.remove(&only);
                        if let Some(next) = app.first_incomplete_step_id() {
                            app.expanded.insert(next);
                        }
                    }
                }
                app.scanning = false;
                app.scan_done = true;
                app.maybe_finish_boot(cx);
                cx.notify();
            });
        })
        .detach();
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

        let valid_steps: HashSet<&str> = self.catalog.steps.iter().map(|s| s.id.as_str()).collect();
        self.expanded.retain(|id| valid_steps.contains(id.as_str()));
        if self.expanded.is_empty()
            && let Some(first) = self.first_incomplete_step_id()
        {
            self.expanded.insert(first);
        }

        self.update_progress_animation();
        self.spawn_installed_scan(cx);
        cx.notify();
    }

    fn toggle_expand(&mut self, step_id: String, cx: &mut Context<Self>) {
        if !self.expanded.remove(&step_id) {
            self.expanded.insert(step_id.clone());
            let entry = self.expand_epochs.entry(step_id).or_insert(0);
            *entry = entry.wrapping_add(1);
        }
        cx.notify();
    }

    fn toggle_sound(&mut self, cx: &mut Context<Self>) {
        self.sound_enabled = !self.sound_enabled;
        if self.sound_enabled {
            sound::play_pop(true);
        }
        cx.notify();
    }

    fn handle_smooth_wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let delta_y: f32 = event.delta.pixel_delta(px(26.0)).y.into();
        if delta_y.abs() < 0.1 {
            return;
        }
        let max_y: f32 = self.scroll_handle.max_offset().y.into();
        if max_y <= 0.0 {
            return;
        }
        let current_y: f32 = (-self.scroll_handle.offset().y).into();
        if !self.smooth_scroll_active {
            self.smooth_scroll_target = current_y.clamp(0.0, max_y);
        }
        // Un pequeño multiplicador hace el desplazamiento con rueda ágil y suave
        self.smooth_scroll_target = (self.smooth_scroll_target - delta_y * 1.15).clamp(0.0, max_y);

        if self.smooth_scroll_active {
            return;
        }
        self.smooth_scroll_active = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        let max_y: f32 = app.scroll_handle.max_offset().y.into();
                        let cur: f32 = (-app.scroll_handle.offset().y).into();
                        let target = app.smooth_scroll_target.clamp(0.0, max_y);
                        let diff = target - cur;
                        if diff.abs() < 0.6 {
                            app.scroll_handle.set_offset(point(px(0.0), -px(target)));
                            app.smooth_scroll_active = false;
                            cx.notify();
                            false
                        } else {
                            let next = cur + diff * 0.24;
                            app.scroll_handle.set_offset(point(px(0.0), -px(next)));
                            cx.notify();
                            true
                        }
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();
    }

    fn open_url(&mut self, url: String, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { winshell::open_url(&url).map_err(|e| format!("{e:#}")) })
                .await;
            if let Err(err) = res {
                log::error!("Error abriendo enlace: {err}");
                let _ = this.update(cx, |app, cx| {
                    app.pending_toasts
                        .push((true, "No se pudo abrir el enlace".to_string(), err));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn open_catalog_file(&mut self, cx: &mut Context<Self>) {
        let path = self.catalog_path.clone();
        cx.spawn(async move |this, cx| {
            let res = cx
                .background_executor()
                .spawn(async move { winshell::open_path(&path).map_err(|e| format!("{e:#}")) })
                .await;
            if let Err(err) = res {
                log::error!("Error abriendo catálogo: {err}");
                let _ = this.update(cx, |app, cx| {
                    app.pending_toasts
                        .push((true, "No se pudo abrir el catálogo".to_string(), err));
                    cx.notify();
                });
            }
        })
        .detach();
    }

    fn reload_catalog_action(&mut self, cx: &mut Context<Self>) {
        self.reload_catalog_internal(cx);
    }

    fn request_install_item(&mut self, item_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = self.catalog.find_item(&item_id) else {
            return;
        };
        if !item.is_installable() {
            return;
        }
        if matches!(
            self.statuses.get(&item_id),
            Some(InstallStatus::Installing | InstallStatus::Queued)
        ) {
            return;
        }

        if let Some(msg) = item.needs_confirmation().map(str::to_string) {
            let item_name = item.name.clone();
            let weak = cx.entity().downgrade();
            let id_for_ok = item_id.clone();

            window.open_dialog(cx, move |dialog, _, _| {
                let weak = weak.clone();
                let id_for_ok = id_for_ok.clone();
                dialog
                    .title(format!("Confirmar instalación — {item_name}"))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(
                                div()
                                    .p_3()
                                    .rounded_lg()
                                    .bg(Palette::warning_soft())
                                    .border_1()
                                    .border_color(Palette::warning())
                                    .flex()
                                    .items_start()
                                    .gap_2p5()
                                    .child(
                                        Icon::new(IconName::TriangleAlert)
                                            .text_color(Palette::warning()),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .text_sm()
                                            .text_color(Palette::text())
                                            .child(msg.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .text_color(Palette::text_muted())
                                    .child("¿Deseas continuar con la instalación?"),
                            ),
                    )
                    .footer(
                        DialogFooter::new()
                            .child(DialogClose::new().trigger(|btn| btn.label("Cancelar")))
                            .child(
                                DialogAction::new().child(
                                    Button::new("confirm-install-ok")
                                        .primary()
                                        .label("Continuar e instalar"),
                                ),
                            ),
                    )
                    .on_ok(move |_, _, cx| {
                        let _ = weak.update(cx, |app, cx| {
                            app.enqueue_item(id_for_ok.clone(), true, cx);
                        });
                        true
                    })
            });
            return;
        }

        self.enqueue_item(item_id, true, cx);
    }

    fn enqueue_item(&mut self, item_id: String, play_sound: bool, cx: &mut Context<Self>) {
        let Some(item) = self.catalog.find_item(&item_id) else {
            return;
        };
        if !item.is_installable() {
            return;
        }
        if matches!(
            self.statuses.get(&item_id),
            Some(InstallStatus::Installing | InstallStatus::Queued)
        ) {
            return;
        }
        if play_sound {
            sound::play_pop(self.sound_enabled);
        }
        self.statuses.insert(item_id.clone(), InstallStatus::Queued);
        self.install_queue.push_back(item_id);
        self.process_next_install(cx);
        cx.notify();
    }

    fn install_step(&mut self, step_id: String, cx: &mut Context<Self>) {
        let Some(step) = self.catalog.steps.iter().find(|s| s.id == step_id) else {
            return;
        };
        let mut skipped_confirm = false;
        let ids: Vec<String> = Catalog::visible_items(step, self.gpu)
            .into_iter()
            .filter(|it| {
                let eligible = it.is_installable()
                    && !matches!(
                        self.statuses.get(&it.id),
                        Some(
                            InstallStatus::Installed
                                | InstallStatus::Installing
                                | InstallStatus::Queued
                        )
                    );
                if eligible && it.needs_confirmation().is_some() {
                    skipped_confirm = true;
                    return false;
                }
                eligible
            })
            .map(|it| it.id.clone())
            .collect();
        if !ids.is_empty() {
            sound::play_pop(self.sound_enabled);
        }
        for id in ids {
            self.enqueue_item(id, false, cx);
        }
        if skipped_confirm {
            self.pending_toasts.push((
                false,
                "Confirmación requerida".to_string(),
                "Algunos programas requieren confirmación manual antes de instalarse.".to_string(),
            ));
            cx.notify();
        }
    }

    fn install_all(&mut self, cx: &mut Context<Self>) {
        let mut skipped_confirm = false;
        let ids: Vec<String> = self
            .catalog
            .steps
            .iter()
            .flat_map(|step| Catalog::visible_items(step, self.gpu))
            .filter(|it| {
                let eligible = it.is_installable()
                    && !matches!(
                        self.statuses.get(&it.id),
                        Some(
                            InstallStatus::Installed
                                | InstallStatus::Installing
                                | InstallStatus::Queued
                        )
                    );
                if eligible && it.needs_confirmation().is_some() {
                    skipped_confirm = true;
                    return false;
                }
                eligible
            })
            .map(|it| it.id.clone())
            .collect();
        if !ids.is_empty() {
            sound::play_pop(self.sound_enabled);
        }
        for id in ids {
            self.enqueue_item(id, false, cx);
        }
        if skipped_confirm {
            self.pending_toasts.push((
                false,
                "Confirmación requerida".to_string(),
                "Algunos programas requieren confirmación manual antes de instalarse.".to_string(),
            ));
            cx.notify();
        }
    }

    fn process_next_install(&mut self, cx: &mut Context<Self>) {
        if self.installing_active {
            return;
        }
        let Some(next_id) = self.install_queue.pop_front() else {
            return;
        };
        let Some(item) = self.catalog.find_item(&next_id) else {
            self.process_next_install(cx);
            return;
        };
        let winget_id = item.winget_id.clone();
        let direct_installer = item.installer.clone();
        if winget_id.is_none() && direct_installer.is_none() {
            self.process_next_install(cx);
            return;
        }
        let item_name = item.name.clone();

        self.installing_active = true;
        self.statuses
            .insert(next_id.clone(), InstallStatus::Installing);
        cx.notify();

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    installer::install_item(winget_id.as_deref(), direct_installer.as_ref())
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                let mut err_toast: Option<String> = None;
                let succeeded = matches!(outcome, InstallOutcome::Success);
                if succeeded {
                    app.batch_had_success = true;
                }
                let status = match outcome {
                    InstallOutcome::Success => InstallStatus::Installed,
                    InstallOutcome::Failed(msg) => {
                        err_toast = Some(format!("{item_name}: {msg}"));
                        InstallStatus::Failed(msg)
                    }
                };
                app.statuses.insert(next_id.clone(), status);
                app.installing_active = false;
                app.update_progress_animation();

                if succeeded
                    && let Some((step_idx, step_id)) = app.step_id_for_item(&next_id)
                    && app.step_metrics(step_idx).is_completed
                {
                    app.expanded.remove(&step_id);
                    if let Some(next_step) = app.first_incomplete_step_id()
                        && app.expanded.insert(next_step.clone())
                    {
                        let e = app.expand_epochs.entry(next_step).or_insert(0);
                        *e = e.wrapping_add(1);
                    }
                }

                if let Some(err) = err_toast {
                    log::warn!("Fallo de instalación: {err}");
                    app.pending_toasts
                        .push((true, "Error de instalación".to_string(), err));
                }

                if app.install_queue.is_empty() {
                    if app.batch_had_success {
                        sound::play_chime(app.sound_enabled);
                    }
                    app.batch_had_success = false;
                } else {
                    app.process_next_install(cx);
                }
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.pending_toasts.is_empty() {
            let toasts = std::mem::take(&mut self.pending_toasts);
            window.defer(cx, move |window, cx| {
                for (is_error, title, msg) in toasts {
                    let note = if is_error {
                        Notification::error(msg).title(title)
                    } else {
                        Notification::warning(msg).title(title)
                    };
                    window.push_notification(note, cx);
                }
            });
        }

        let sound_icon = if self.sound_enabled {
            IconName::Volume2
        } else {
            IconName::VolumeX
        };
        let sound_tip = if self.sound_enabled {
            "Sonidos activados (clic para silenciar)"
        } else {
            "Sonidos silenciados (clic para activar)"
        };

        // Barra de título personalizada en Rust (sin la barra nativa de Windows)
        let title_bar = TitleBar::new()
            .bg(Palette::header())
            .border_b_1()
            .border_color(Palette::border())
            .child(
                div()
                    .flex_1()
                    .pr_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(img(self.logo.clone()).size(px(18.0)).rounded_sm())
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(Palette::text())
                                    .child("SetUpper"),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(Palette::chip_bg())
                                    .text_xs()
                                    .text_color(Palette::text_subtle())
                                    .child(format!("v{}", env!("CARGO_PKG_VERSION"))),
                            ),
                    )
                    .child(
                        Button::new("btn-toggle-sound")
                            .ghost()
                            .icon(sound_icon)
                            .tooltip(sound_tip)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.toggle_sound(cx);
                            })),
                    ),
            );

        let body = if self.booting {
            render_splash(self.logo.clone())
        } else {
            let compact = window.viewport_size().width < px(760.0);
            let pad_x = if compact { px(12.0) } else { px(24.0) };

            let (completed_steps, total_steps) = self.progress_counts();
            let current_step_id = self
                .catalog
                .steps
                .iter()
                .enumerate()
                .find(|(idx, _)| {
                    let m = self.step_metrics(*idx);
                    !m.is_download_only && !m.is_completed
                })
                .map(|(_, s)| s.id.clone());

            let pending_installs: usize = (0..self.catalog.steps.len())
                .map(|idx| self.step_metrics(idx).pending)
                .sum();

            let header = render_header(
                HeaderProps {
                    logo: self.logo.clone(),
                    compact,
                    scanning: self.scanning,
                    completed_steps,
                    total_steps,
                    progress_from: self.progress_from,
                    progress_to: self.progress_to,
                    progress_epoch: self.progress_epoch,
                    pending_installs,
                    update: self.available_update.as_ref(),
                    updating: self.updating,
                },
                cx,
                Self::open_catalog_file,
                Self::reload_catalog_action,
                Self::install_all,
                Self::apply_update,
            );

            let steps_len = self.catalog.steps.len();
            let mut step_elements = Vec::with_capacity(steps_len);
            for idx in 0..steps_len {
                let m = self.step_metrics(idx);
                let step = &self.catalog.steps[idx];
                let visible_items = Catalog::visible_items(step, self.gpu);
                let is_current = current_step_id.as_deref() == Some(step.id.as_str());
                let is_expanded = self.expanded.contains(&step.id);
                let expand_epoch = self.expand_epochs.get(&step.id).copied().unwrap_or(0);

                step_elements.push(render_step(
                    StepViewProps {
                        step,
                        visible_items: &visible_items,
                        index: idx,
                        is_last: idx + 1 == steps_len,
                        is_current,
                        is_completed: m.is_completed,
                        is_download_only: m.is_download_only,
                        is_expanded,
                        installed_count: m.installed,
                        installable_count: m.installable,
                        pending_in_step: m.pending,
                        compact,
                        gpu: self.gpu,
                        anim_epoch: self.anim_epoch,
                        expand_epoch,
                        statuses: &self.statuses,
                    },
                    cx,
                    Self::toggle_expand,
                    Self::install_step,
                    Self::request_install_item,
                    Self::open_url,
                ));
            }

            let queue_len = self.install_queue.len() + usize::from(self.installing_active);
            let gpu_label = match self.gpu {
                GpuVendor::Unknown => "GPU no detectada".to_string(),
                v => format!("GPU: {}", v.label()),
            };

            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(header)
                .child(
                    div()
                        .id("main-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll_handle)
                        .vertical_scrollbar(&self.scroll_handle)
                        .on_scroll(cx.listener(|this, ev, _, cx| {
                            this.handle_smooth_wheel(ev, cx);
                        }))
                        .child(
                            div()
                                .w_full()
                                .max_w(px(980.0))
                                .mx_auto()
                                .px(pad_x)
                                .py_6()
                                .flex()
                                .flex_col()
                                .when_some(self.catalog_warning.clone(), |this, warn| {
                                    this.child(
                                        div()
                                            .mb_5()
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
                                .children(step_elements),
                        ),
                )
                .child(
                    div()
                        .h(px(30.0))
                        .px(pad_x)
                        .border_t_1()
                        .border_color(Palette::border())
                        .bg(Palette::header())
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_4()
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
                                .flex_shrink_0()
                                .when(self.scanning, |this| {
                                    this.child(
                                        div()
                                            .text_color(Palette::accent())
                                            .child("Analizando sistema..."),
                                    )
                                })
                                .when(!compact, |this| this.child(gpu_label))
                                .when(queue_len > 0, |this| {
                                    this.child(
                                        div()
                                            .text_color(Palette::accent())
                                            .child(format!("En cola: {queue_len}")),
                                    )
                                }),
                        ),
                )
                .with_animation(
                    "main-enter",
                    Animation::new(Duration::from_millis(340)).with_easing(ease_out_quint()),
                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 12.0)),
                )
                .into_any_element()
        };

        div()
            .size_full()
            .bg(Palette::bg())
            .text_color(Palette::text())
            .font_family("Google Sans")
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(title_bar)
            .child(body)
    }
}
