use super::{
    header::{HeaderProps, render_header},
    splash::render_splash,
    step::{StepViewProps, render_step},
    theme::Palette,
    tweaks::{
        ALL_TWEAK_OPTIONS, TweakOption, TweaksCallbacks, TweaksViewProps, render_tweaks_section,
        tweaks_matches_search,
    },
};
use crate::catalog::{self, Catalog};
use crate::gpu::{self, GpuVendor};
use crate::installed;
use crate::installer::{
    self, ActivityPhase, ActivitySlot, ActivityUpdate, InstallOutcome, InstallStatus,
};
use crate::sound;
use crate::tweaks::{self, BLOATWARE_APPS, TweakSnapshot};
use crate::updater::{self, AvailableUpdate};
use crate::watcher::CatalogWatcher;
use crate::winshell;
use gpui_kit::{
    Animation, AnimationExt, AppContext, BoxShadow, Context, Entity, FontWeight, Image,
    ImageFormat, InteractiveElement, IntoElement, ParentElement, Render, ScrollEvent, ScrollHandle,
    StatefulInteractiveElement, Styled, Subscription, Window,
    assets::IconName,
    component::{
        Icon, TitleBar, WindowExt,
        button::{Button, ButtonVariants},
        dialog::{DialogAction, DialogClose, DialogFooter},
        input::{InputEvent, InputState},
        notification::Notification,
        scroll::Scrollbar,
        spinner::Spinner,
    },
    div, ease_in_out, ease_out_quint, hsla, img, point,
    prelude::FluentBuilder,
    px, relative,
};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum SelectionKind {
    App(String),
    Tweak(TweakOption),
    Bloatware(String),
}

#[derive(Debug, Clone)]
struct SelectedEntry {
    seq: u64,
    kind: SelectionKind,
    label: String,
}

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
    collapsing: HashMap<String, u64>,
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
    smooth_scroll_last: Option<Instant>,
    activity_slot: ActivitySlot,
    current_activity: Option<ActivityUpdate>,
    search_input: Entity<InputState>,
    search_query: String,
    category_filter: Option<String>,
    filter_menu_open: bool,
    _search_subscription: Subscription,
    tweaks: TweakSnapshot,
    tweaks_expanded: bool,
    tweaks_collapsing: bool,
    tweaks_collapse_epoch: u64,
    tweaks_expand_epoch: u64,
    tweaks_busy: bool,
    tweaks_busy_label: Option<String>,
    selected_bloatware: HashSet<String>,
    selected_apps: HashSet<String>,
    selected_tweaks: HashSet<TweakOption>,
    selected_entries: Vec<SelectedEntry>,
    selection_seq: u64,
    setup_dock_epoch: u64,
    setup_list_expanded: bool,
    setup_list_collapsing: bool,
    setup_list_epoch: u64,
    setup_list_scroll_handle: ScrollHandle,
    setup_list_scroll_target: f32,
    setup_list_scroll_active: bool,
    setup_list_scroll_last: Option<Instant>,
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
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let logo = Arc::new(Image::from_bytes(ImageFormat::Svg, LOGO_SVG.to_vec()));
        let loaded = catalog::load_catalog();

        let search_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("Buscar programa, driver o tweak..."));
        let search_sub = cx.subscribe(&search_input, |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let next = input.read(cx).value().to_string();
                if next != this.search_query {
                    this.search_query = next;
                    this.scroll_handle.set_offset(point(px(0.0), px(0.0)));
                    this.smooth_scroll_target = 0.0;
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
            collapsing: HashMap::new(),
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
            smooth_scroll_last: None,
            activity_slot: Arc::new(Mutex::new(None)),
            current_activity: None,
            search_input,
            search_query: String::new(),
            category_filter: None,
            filter_menu_open: false,
            _search_subscription: search_sub,
            tweaks: TweakSnapshot::default(),
            tweaks_expanded: false,
            tweaks_collapsing: false,
            tweaks_collapse_epoch: 0,
            tweaks_expand_epoch: 0,
            tweaks_busy: false,
            tweaks_busy_label: None,
            selected_bloatware: HashSet::new(),
            selected_apps: HashSet::new(),
            selected_tweaks: HashSet::new(),
            selected_entries: Vec::new(),
            selection_seq: 0,
            setup_dock_epoch: 0,
            setup_list_expanded: true,
            setup_list_collapsing: false,
            setup_list_epoch: 0,
            setup_list_scroll_handle: ScrollHandle::new(),
            setup_list_scroll_target: 0.0,
            setup_list_scroll_active: false,
            setup_list_scroll_last: None,
            pending_toasts: Vec::new(),
            _watcher: watcher,
        };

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
        let installable_items: Vec<_> = visible
            .iter()
            .filter(|it| it.is_installable() && it.matches_gpu(self.gpu))
            .collect();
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
            let (detected_gpu, found_winget, found_local, tweak_snap) = cx
                .background_executor()
                .spawn(async move {
                    let g = if need_gpu {
                        Some(gpu::detect_gpu())
                    } else {
                        None
                    };
                    let wg = installed::detect_installed_winget_ids();
                    let loc = installed::detect_local_installed_ids(&catalog_snapshot);
                    let tw = tweaks::scan_tweaks();
                    (g, wg, loc, tw)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                if let Some(g) = detected_gpu {
                    app.gpu = g;
                }
                app.tweaks = tweak_snap;
                app.selected_bloatware
                    .retain(|p| app.tweaks.installed_bloatware.contains(p));
                app.selected_entries.retain(|e| match &e.kind {
                    SelectionKind::Bloatware(p) => app.tweaks.installed_bloatware.contains(p),
                    _ => true,
                });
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
        if let Some(filter) = &self.category_filter
            && filter != "tweaks"
            && !valid_steps.contains(filter.as_str())
        {
            self.category_filter = None;
        }

        self.update_progress_animation();
        self.spawn_installed_scan(cx);
        cx.notify();
    }

    fn set_filter_open(&mut self, open: bool, cx: &mut Context<Self>) {
        self.filter_menu_open = open;
        cx.notify();
    }

    fn select_category(&mut self, category: Option<String>, cx: &mut Context<Self>) {
        self.category_filter = category;
        self.filter_menu_open = false;
        self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
        self.smooth_scroll_target = 0.0;
        cx.notify();
    }

    fn clear_search_and_filter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.search_query.clear();
        self.category_filter = None;
        self.filter_menu_open = false;
        self.search_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
        self.smooth_scroll_target = 0.0;
        cx.notify();
    }

    fn toggle_tweaks_expand(&mut self, cx: &mut Context<Self>) {
        if self.tweaks_expanded {
            self.tweaks_expanded = false;
            self.tweaks_collapsing = true;
            self.tweaks_expand_epoch = self.tweaks_expand_epoch.wrapping_add(1);
            self.tweaks_collapse_epoch = self.tweaks_expand_epoch;
            let expected_epoch = self.tweaks_collapse_epoch;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(230))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.tweaks_collapsing && app.tweaks_collapse_epoch == expected_epoch {
                        app.tweaks_collapsing = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            self.tweaks_collapsing = false;
            self.tweaks_expanded = true;
            self.tweaks_expand_epoch = self.tweaks_expand_epoch.wrapping_add(1);
        }
        cx.notify();
    }

    fn run_tweak_task(
        &mut self,
        label: &'static str,
        cx: &mut Context<Self>,
        job: impl FnOnce() -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.tweaks_busy {
            return;
        }
        sound::play_pop(self.sound_enabled);
        self.tweaks_busy = true;
        self.tweaks_busy_label = Some(label.to_string());
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (res, snap) = cx
                .background_executor()
                .spawn(async move {
                    let r = job().map_err(|e| format!("{e:#}"));
                    let s = tweaks::scan_tweaks();
                    (r, s)
                })
                .await;
            let _ = this.update(cx, |app, cx| {
                app.tweaks_busy = false;
                app.tweaks_busy_label = None;
                app.tweaks = snap;
                app.selected_bloatware
                    .retain(|p| app.tweaks.installed_bloatware.contains(p));
                match res {
                    Ok(msg) => {
                        sound::play_chime(app.sound_enabled);
                        app.pending_toasts
                            .push((false, "Tweak aplicado".to_string(), msg));
                    }
                    Err(err) => {
                        log::warn!("Error aplicando tweak: {err}");
                        app.pending_toasts
                            .push((true, "Error en tweak".to_string(), err));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn set_power_plan(&mut self, high_perf: bool, cx: &mut Context<Self>) {
        self.run_tweak_task("Cambiando plan...", cx, move || {
            if high_perf {
                tweaks::set_high_performance_plan()
            } else {
                tweaks::set_balanced_plan()
            }
        });
    }

    fn set_hibernation(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando hibernación...", cx, move || {
            tweaks::set_hibernation(enabled)
        });
    }

    fn set_standby_timeout(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando suspensión...", cx, move || {
            tweaks::set_standby_timeout_ac(minutes)
        });
    }

    fn set_monitor_timeout(&mut self, minutes: u32, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando pantalla...", cx, move || {
            tweaks::set_monitor_timeout_ac(minutes)
        });
    }

    fn set_mouse_accel(&mut self, disable: bool, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando ratón...", cx, move || {
            tweaks::set_mouse_acceleration(disable)
        });
    }

    fn set_telemetry(&mut self, disable: bool, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando telemetría...", cx, move || {
            tweaks::set_basic_telemetry(disable)
        });
    }

    fn set_defender_realtime(&mut self, disable: bool, cx: &mut Context<Self>) {
        self.run_tweak_task("Ajustando Windows Defender...", cx, move || {
            tweaks::set_defender_realtime(disable)
        });
    }

    fn push_selection_entry(&mut self, kind: SelectionKind, label: String) {
        if self.selected_entries.is_empty() {
            self.setup_dock_epoch = self.setup_dock_epoch.wrapping_add(1);
            self.setup_list_expanded = true;
            self.setup_list_collapsing = false;
        }
        self.selection_seq = self.selection_seq.wrapping_add(1);
        let seq = self.selection_seq;
        self.selected_entries.push(SelectedEntry { seq, kind, label });
    }

    fn toggle_setup_list(&mut self, cx: &mut Context<Self>) {
        if self.setup_list_expanded {
            self.setup_list_expanded = false;
            self.setup_list_collapsing = true;
            self.setup_list_epoch = self.setup_list_epoch.wrapping_add(1);
            let expected = self.setup_list_epoch;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(270))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.setup_list_collapsing && app.setup_list_epoch == expected {
                        app.setup_list_collapsing = false;
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            self.setup_list_collapsing = false;
            self.setup_list_expanded = true;
            self.setup_list_epoch = self.setup_list_epoch.wrapping_add(1);
        }
        cx.notify();
    }

    fn toggle_select_step(&mut self, step_id: String, cx: &mut Context<Self>) {
        let Some(step) = self.catalog.steps.iter().find(|s| s.id == step_id) else {
            return;
        };
        let ids: Vec<String> = Catalog::visible_items(step, self.gpu)
            .into_iter()
            .map(|it| it.id.clone())
            .collect();
        self.toggle_select_group(ids, cx);
    }

    fn toggle_select_group(&mut self, item_ids: Vec<String>, cx: &mut Context<Self>) {
        if item_ids.is_empty() {
            return;
        }
        let all_selected = item_ids.iter().all(|id| self.selected_apps.contains(id));
        if all_selected {
            let remove_set: HashSet<&str> = item_ids.iter().map(String::as_str).collect();
            self.selected_apps
                .retain(|id| !remove_set.contains(id.as_str()));
            self.selected_entries.retain(|e| match &e.kind {
                SelectionKind::App(id) => !remove_set.contains(id.as_str()),
                _ => true,
            });
        } else {
            let mut added = false;
            for id in item_ids {
                if !self.selected_apps.contains(&id)
                    && let Some(item) = self.catalog.find_item(&id)
                {
                    let label = item.name.clone();
                    self.selected_apps.insert(id.clone());
                    self.push_selection_entry(SelectionKind::App(id), label);
                    added = true;
                }
            }
            if added {
                sound::play_pop(self.sound_enabled);
            }
        }
        cx.notify();
    }

    fn toggle_select_all_tweaks(&mut self, cx: &mut Context<Self>) {
        let all_selected = ALL_TWEAK_OPTIONS
            .iter()
            .all(|o| self.selected_tweaks.contains(o));
        if all_selected {
            self.selected_tweaks.clear();
            self.selected_entries
                .retain(|e| !matches!(e.kind, SelectionKind::Tweak(_)));
        } else {
            let mut added = false;
            for &opt in ALL_TWEAK_OPTIONS {
                if self.selected_tweaks.insert(opt) {
                    self.push_selection_entry(SelectionKind::Tweak(opt), opt.label().to_string());
                    added = true;
                }
            }
            if added {
                sound::play_pop(self.sound_enabled);
            }
        }
        cx.notify();
    }

    fn toggle_select_app(&mut self, item_id: String, cx: &mut Context<Self>) {
        let kind = SelectionKind::App(item_id.clone());
        if self.selected_apps.remove(&item_id) {
            self.selected_entries.retain(|e| e.kind != kind);
        } else if let Some(item) = self.catalog.find_item(&item_id) {
            let label = item.name.clone();
            self.selected_apps.insert(item_id);
            self.push_selection_entry(kind, label);
            sound::play_pop(self.sound_enabled);
        }
        cx.notify();
    }

    fn toggle_select_tweak(&mut self, opt: TweakOption, cx: &mut Context<Self>) {
        let kind = SelectionKind::Tweak(opt);
        if self.selected_tweaks.remove(&opt) {
            self.selected_entries.retain(|e| e.kind != kind);
        } else {
            self.selected_tweaks.insert(opt);
            self.push_selection_entry(kind, opt.label().to_string());
            sound::play_pop(self.sound_enabled);
        }
        cx.notify();
    }

    fn toggle_bloatware(&mut self, pkg: String, cx: &mut Context<Self>) {
        let kind = SelectionKind::Bloatware(pkg.clone());
        if self.selected_bloatware.remove(&pkg) {
            self.selected_entries.retain(|e| e.kind != kind);
        } else {
            let label = BLOATWARE_APPS
                .iter()
                .find(|a| a.package_pattern == pkg)
                .map(|a| format!("Quitar {}", a.name))
                .unwrap_or_else(|| format!("Quitar {pkg}"));
            self.selected_bloatware.insert(pkg);
            self.push_selection_entry(kind, label);
            sound::play_pop(self.sound_enabled);
        }
        cx.notify();
    }

    fn select_all_bloatware(&mut self, cx: &mut Context<Self>) {
        for app in BLOATWARE_APPS {
            if self.tweaks.installed_bloatware.contains(app.package_pattern)
                && self
                    .selected_bloatware
                    .insert(app.package_pattern.to_string())
            {
                let kind = SelectionKind::Bloatware(app.package_pattern.to_string());
                self.push_selection_entry(kind, format!("Quitar {}", app.name));
            }
        }
        cx.notify();
    }

    fn clear_bloatware(&mut self, cx: &mut Context<Self>) {
        self.selected_bloatware.clear();
        self.selected_entries
            .retain(|e| !matches!(e.kind, SelectionKind::Bloatware(_)));
        cx.notify();
    }

    fn remove_selected_entry(&mut self, kind: SelectionKind, cx: &mut Context<Self>) {
        match &kind {
            SelectionKind::App(id) => {
                self.selected_apps.remove(id);
            }
            SelectionKind::Tweak(opt) => {
                self.selected_tweaks.remove(opt);
            }
            SelectionKind::Bloatware(pkg) => {
                self.selected_bloatware.remove(pkg);
            }
        }
        self.selected_entries.retain(|e| e.kind != kind);
        cx.notify();
    }

    fn clear_all_selections(&mut self, cx: &mut Context<Self>) {
        self.selected_apps.clear();
        self.selected_tweaks.clear();
        self.selected_bloatware.clear();
        self.selected_entries.clear();
        cx.notify();
    }

    fn run_selected_setup(&mut self, cx: &mut Context<Self>) {
        if self.selected_entries.is_empty() {
            return;
        }
        sound::play_pop(self.sound_enabled);

        let entries = std::mem::take(&mut self.selected_entries);
        self.selected_apps.clear();
        self.selected_tweaks.clear();
        self.selected_bloatware.clear();

        let mut app_ids = Vec::new();
        let mut download_urls = Vec::new();
        let mut tweaks_to_run = Vec::new();
        let mut bloat_to_remove = Vec::new();

        for entry in entries {
            match entry.kind {
                SelectionKind::App(id) => {
                    if let Some(item) = self.catalog.find_item(&id) {
                        if item.is_installable() {
                            app_ids.push(id);
                        } else if let Some(url) = item.primary_link() {
                            download_urls.push(url.to_string());
                        }
                    }
                }
                SelectionKind::Tweak(opt) => tweaks_to_run.push(opt),
                SelectionKind::Bloatware(pkg) => bloat_to_remove.push(pkg),
            }
        }

        for id in app_ids {
            self.enqueue_item(id, false, cx);
        }
        for url in download_urls {
            self.open_url(url, cx);
        }

        if !tweaks_to_run.is_empty() || !bloat_to_remove.is_empty() {
            self.run_tweak_batch(tweaks_to_run, bloat_to_remove, cx);
        }
        cx.notify();
    }

    fn run_tweak_batch(
        &mut self,
        tweaks_list: Vec<TweakOption>,
        bloat_list: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        if self.tweaks_busy {
            self.pending_toasts.push((
                false,
                "Tweaks en curso".to_string(),
                "Espera a que finalice la tarea de tweaks actual.".to_string(),
            ));
            return;
        }
        let total = tweaks_list.len() + usize::from(!bloat_list.is_empty());
        self.tweaks_busy = true;
        self.tweaks_busy_label = Some(format!("Aplicando SETUP ({total})..."));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (ok_count, errors, snap) = cx
                .background_executor()
                .spawn(async move {
                    let mut ok_count = 0usize;
                    let mut errors = Vec::new();
                    for opt in tweaks_list {
                        let res = match opt {
                            TweakOption::HighPerformance => tweaks::set_high_performance_plan(),
                            TweakOption::DisableHibernation => tweaks::set_hibernation(false),
                            TweakOption::DisableSleepAndMonitor => {
                                tweaks::set_standby_timeout_ac(0)
                                    .and_then(|_| tweaks::set_monitor_timeout_ac(0))
                            }
                            TweakOption::DisableMouseAccel => tweaks::set_mouse_acceleration(true),
                            TweakOption::DisableTelemetry => tweaks::set_basic_telemetry(true),
                            TweakOption::DisableDefender => tweaks::set_defender_realtime(true),
                        };
                        match res {
                            Ok(_) => ok_count += 1,
                            Err(e) => errors.push(format!("{}: {e:#}", opt.label())),
                        }
                    }
                    if !bloat_list.is_empty() {
                        match tweaks::remove_bloatware_packages(&bloat_list) {
                            Ok(_) => ok_count += 1,
                            Err(e) => errors.push(format!("Bloatware: {e:#}")),
                        }
                    }
                    let snap = tweaks::scan_tweaks();
                    (ok_count, errors, snap)
                })
                .await;

            let _ = this.update(cx, |app, cx| {
                app.tweaks_busy = false;
                app.tweaks_busy_label = None;
                app.tweaks = snap;
                app.selected_bloatware
                    .retain(|p| app.tweaks.installed_bloatware.contains(p));
                app.selected_entries.retain(|e| match &e.kind {
                    SelectionKind::Bloatware(p) => app.tweaks.installed_bloatware.contains(p),
                    _ => true,
                });
                if ok_count > 0 {
                    sound::play_chime(app.sound_enabled);
                }
                if errors.is_empty() {
                    app.pending_toasts.push((
                        false,
                        "SETUP completado".to_string(),
                        format!("Se aplicaron {ok_count} ajuste(s) de Windows."),
                    ));
                } else {
                    app.pending_toasts.push((
                        true,
                        "Algunos tweaks fallaron".to_string(),
                        errors.join(" · "),
                    ));
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn confirm_remove_bloatware(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let packages: Vec<String> = self.selected_bloatware.iter().cloned().collect();
        if packages.is_empty() || self.tweaks_busy {
            return;
        }
        let count = packages.len();
        let weak = cx.entity().downgrade();
        window.open_dialog(cx, move |dialog, _, _| {
            let weak = weak.clone();
            let pkgs = packages.clone();
            dialog
                .title(format!("Desinstalar {count} app(s) bloatware"))
                .child(
                    div()
                        .p_3()
                        .rounded(px(2.0))
                        .bg(Palette::warning_soft())
                        .border_1()
                        .border_color(Palette::warning())
                        .flex()
                        .items_start()
                        .gap_2p5()
                        .child(Icon::new(IconName::TriangleAlert).text_color(Palette::warning()))
                        .child(
                            div()
                                .flex_1()
                                .text_sm()
                                .text_color(Palette::text())
                                .child(format!(
                                    "Se desinstalarán {count} aplicación(es) preinstalada(s) del usuario actual. Podrás reinstalarlas después desde Microsoft Store si las necesitas."
                                )),
                        ),
                )
                .footer(
                    DialogFooter::new()
                        .child(DialogClose::new().trigger(|btn| btn.label("Cancelar")))
                        .child(
                            DialogAction::new().child(
                                Button::new("confirm-remove-bloat-ok")
                                    .primary()
                                    .label("Desinstalar ahora"),
                            ),
                        ),
                )
                .on_ok(move |_, _, cx| {
                    let pkgs_run = pkgs.clone();
                    let _ = weak.update(cx, |app, cx| {
                        app.run_tweak_task("Desinstalando apps...", cx, move || {
                            tweaks::remove_bloatware_packages(&pkgs_run)
                        });
                    });
                    true
                })
        });
    }

    fn toggle_expand(&mut self, step_id: String, cx: &mut Context<Self>) {
        if self.expanded.remove(&step_id) {
            let entry = self.expand_epochs.entry(step_id.clone()).or_insert(0);
            *entry = entry.wrapping_add(1);
            let expected_epoch = *entry;
            self.collapsing.insert(step_id.clone(), expected_epoch);
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(230))
                    .await;
                let _ = this.update(cx, |app, cx| {
                    if app.collapsing.get(&step_id).copied() == Some(expected_epoch) {
                        app.collapsing.remove(&step_id);
                        cx.notify();
                    }
                });
            })
            .detach();
        } else {
            self.collapsing.remove(&step_id);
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

    fn handle_smooth_wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta_y: f32 = event.delta.pixel_delta(px(30.0)).y.into();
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
        self.smooth_scroll_target = (self.smooth_scroll_target - delta_y * 1.35).clamp(0.0, max_y);

        if !self.smooth_scroll_active {
            self.smooth_scroll_active = true;
            self.smooth_scroll_last = Some(Instant::now());
            self.schedule_scroll_frame(window, cx);
        }
    }

    fn schedule_scroll_frame(&self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            let mut keep_going = false;
            let _ = weak.update(cx, |app, cx| {
                let now = Instant::now();
                let dt = app
                    .smooth_scroll_last
                    .map(|prev| now.duration_since(prev).as_secs_f32())
                    .unwrap_or(1.0 / 120.0)
                    .clamp(0.001, 0.05);
                app.smooth_scroll_last = Some(now);

                let max_y: f32 = app.scroll_handle.max_offset().y.into();
                let cur: f32 = (-app.scroll_handle.offset().y).into();
                let target = app.smooth_scroll_target.clamp(0.0, max_y);
                let diff = target - cur;

                if diff.abs() < 0.35 {
                    app.scroll_handle.set_offset(point(px(0.0), -px(target)));
                    app.smooth_scroll_active = false;
                    app.smooth_scroll_last = None;
                    cx.notify();
                } else {
                    // Amortiguación exponencial independiente de los Hz del monitor (60/120/144/240 Hz)
                    let alpha = 1.0 - (-14.0 * dt).exp();
                    let next = cur + diff * alpha;
                    app.scroll_handle.set_offset(point(px(0.0), -px(next)));
                    keep_going = true;
                    cx.notify();
                }
            });
            if keep_going {
                let _ = weak.update(cx, |app, cx| {
                    app.schedule_scroll_frame(window, cx);
                });
            }
        });
    }

    fn handle_setup_list_wheel(
        &mut self,
        event: &ScrollEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let delta_y: f32 = event.delta.pixel_delta(px(30.0)).y.into();
        if delta_y.abs() < 0.1 {
            return;
        }
        let max_y: f32 = self.setup_list_scroll_handle.max_offset().y.into();
        if max_y <= 0.0 {
            return;
        }
        let current_y: f32 = (-self.setup_list_scroll_handle.offset().y).into();
        if !self.setup_list_scroll_active {
            self.setup_list_scroll_target = current_y.clamp(0.0, max_y);
        }
        self.setup_list_scroll_target =
            (self.setup_list_scroll_target - delta_y * 1.35).clamp(0.0, max_y);

        if !self.setup_list_scroll_active {
            self.setup_list_scroll_active = true;
            self.setup_list_scroll_last = Some(Instant::now());
            self.schedule_setup_list_scroll_frame(window, cx);
        }
    }

    fn schedule_setup_list_scroll_frame(&self, window: &mut Window, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        window.on_next_frame(move |window, cx| {
            let mut keep_going = false;
            let _ = weak.update(cx, |app, cx| {
                let now = Instant::now();
                let dt = app
                    .setup_list_scroll_last
                    .map(|prev| now.duration_since(prev).as_secs_f32())
                    .unwrap_or(1.0 / 120.0)
                    .clamp(0.001, 0.05);
                app.setup_list_scroll_last = Some(now);

                let max_y: f32 = app.setup_list_scroll_handle.max_offset().y.into();
                let cur: f32 = (-app.setup_list_scroll_handle.offset().y).into();
                let target = app.setup_list_scroll_target.clamp(0.0, max_y);
                let diff = target - cur;

                if diff.abs() < 0.35 {
                    app.setup_list_scroll_handle
                        .set_offset(point(px(0.0), -px(target)));
                    app.setup_list_scroll_active = false;
                    app.setup_list_scroll_last = None;
                    cx.notify();
                } else {
                    let alpha = 1.0 - (-14.0 * dt).exp();
                    let next = cur + diff * alpha;
                    app.setup_list_scroll_handle
                        .set_offset(point(px(0.0), -px(next)));
                    keep_going = true;
                    cx.notify();
                }
            });
            if keep_going {
                let _ = weak.update(cx, |app, cx| {
                    app.schedule_setup_list_scroll_frame(window, cx);
                });
            }
        });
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
                                    .rounded(px(2.0))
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
                    && it.matches_gpu(self.gpu)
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
                    && it.matches_gpu(self.gpu)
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
        let initial_activity = ActivityUpdate {
            item_name: item_name.clone(),
            phase: ActivityPhase::Resolving,
            detail: None,
            progress: None,
            downloaded_bytes: 0,
            total_bytes: None,
            speed_bps: None,
        };
        installer::publish_activity(&self.activity_slot, initial_activity.clone());
        self.current_activity = Some(initial_activity);
        cx.notify();

        let slot_for_worker = self.activity_slot.clone();
        let slot_for_poll = self.activity_slot.clone();
        let name_for_worker = item_name.clone();

        // Sondeo ligero solo mientras hay instalación activa para reflejar fase/velocidad/progreso
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(110))
                    .await;
                let keep_going = this
                    .update(cx, |app, cx| {
                        if !app.installing_active {
                            return false;
                        }
                        if let Ok(guard) = slot_for_poll.lock() {
                            app.current_activity = guard.clone();
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        })
        .detach();

        cx.spawn(async move |this, cx| {
            let outcome = cx
                .background_executor()
                .spawn(async move {
                    installer::install_item(
                        &name_for_worker,
                        winget_id.as_deref(),
                        direct_installer.as_ref(),
                        &slot_for_worker,
                    )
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
                app.current_activity = None;
                if let Ok(mut guard) = app.activity_slot.lock() {
                    *guard = None;
                }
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
                                    .rounded(px(2.0))
                                    .border_1()
                                    .border_color(Palette::border())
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

            let mut category_options: Vec<(String, String)> = self
                .catalog
                .steps
                .iter()
                .map(|s| (s.id.clone(), s.title.clone()))
                .collect();
            category_options.push((
                "tweaks".to_string(),
                "Tweaks y optimización de Windows".to_string(),
            ));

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
                    search_input: &self.search_input,
                    category_options: &category_options,
                    active_category: self.category_filter.as_deref(),
                    filter_menu_open: self.filter_menu_open,
                },
                cx,
                Self::open_catalog_file,
                Self::reload_catalog_action,
                Self::install_all,
                Self::apply_update,
                Self::set_filter_open,
                Self::select_category,
            );

            let query_lower = self.search_query.trim().to_ascii_lowercase();
            let has_query = !query_lower.is_empty();
            let active_filter = self.category_filter.as_deref();

            let show_tweaks = (active_filter.is_none() || active_filter == Some("tweaks"))
                && tweaks_matches_search(&query_lower);

            let mut filtered_steps: Vec<(usize, Vec<&crate::catalog::Item>)> = Vec::new();
            for (idx, step) in self.catalog.steps.iter().enumerate() {
                if let Some(f) = active_filter
                    && f != step.id
                {
                    continue;
                }
                let visible = Catalog::visible_items(step, self.gpu);
                if has_query {
                    let step_title_match = step.title.to_ascii_lowercase().contains(&query_lower);
                    let matching_items: Vec<_> = if step_title_match {
                        visible
                    } else {
                        visible
                            .into_iter()
                            .filter(|it| {
                                it.name.to_ascii_lowercase().contains(&query_lower)
                                    || it.description.to_ascii_lowercase().contains(&query_lower)
                                    || it
                                        .winget_id
                                        .as_deref()
                                        .map(|w| w.to_ascii_lowercase().contains(&query_lower))
                                        .unwrap_or(false)
                            })
                            .collect()
                    };
                    if !matching_items.is_empty() {
                        filtered_steps.push((idx, matching_items));
                    }
                } else {
                    filtered_steps.push((idx, visible));
                }
            }

            let mut step_elements = Vec::with_capacity(filtered_steps.len() + 1);
            let total_visible_cards = filtered_steps.len() + usize::from(show_tweaks);
            let force_expand = has_query || active_filter.is_some();

            for (render_pos, (idx, visible_items)) in filtered_steps.into_iter().enumerate() {
                let m = self.step_metrics(idx);
                let step = &self.catalog.steps[idx];
                let is_current = current_step_id.as_deref() == Some(step.id.as_str());
                let is_expanded = force_expand || self.expanded.contains(&step.id);
                let is_collapsing = !is_expanded && self.collapsing.contains_key(&step.id);
                let expand_epoch = self.expand_epochs.get(&step.id).copied().unwrap_or(0);

                step_elements.push(render_step(
                    StepViewProps {
                        step,
                        visible_items: &visible_items,
                        index: idx,
                        is_last: render_pos + 1 == total_visible_cards,
                        is_current,
                        is_completed: m.is_completed,
                        is_download_only: m.is_download_only,
                        is_expanded,
                        is_collapsing,
                        installed_count: m.installed,
                        installable_count: m.installable,
                        pending_in_step: m.pending,
                        compact,
                        gpu: self.gpu,
                        anim_epoch: self.anim_epoch,
                        expand_epoch,
                        statuses: &self.statuses,
                        selected_apps: &self.selected_apps,
                    },
                    cx,
                    Self::toggle_expand,
                    Self::install_step,
                    Self::request_install_item,
                    Self::open_url,
                    Self::toggle_select_app,
                    Self::toggle_select_step,
                    Self::toggle_select_group,
                ));
            }

            if show_tweaks {
                let tweaks_is_expanded = force_expand || self.tweaks_expanded;
                let tweaks_is_collapsing = !tweaks_is_expanded && self.tweaks_collapsing;
                step_elements.push(render_tweaks_section(
                    TweaksViewProps {
                        snapshot: &self.tweaks,
                        selected_bloatware: &self.selected_bloatware,
                        selected_tweaks: &self.selected_tweaks,
                        busy: self.tweaks_busy,
                        busy_label: self.tweaks_busy_label.as_deref(),
                        is_expanded: tweaks_is_expanded,
                        is_collapsing: tweaks_is_collapsing,
                        is_last: true,
                        compact,
                        anim_epoch: self.anim_epoch,
                        expand_epoch: self.tweaks_expand_epoch,
                        search_query: &query_lower,
                    },
                    cx,
                    TweaksCallbacks {
                        on_toggle_expand: Self::toggle_tweaks_expand,
                        on_set_power_plan: Self::set_power_plan,
                        on_set_hibernation: Self::set_hibernation,
                        on_set_standby_timeout: Self::set_standby_timeout,
                        on_set_monitor_timeout: Self::set_monitor_timeout,
                        on_set_mouse_accel: Self::set_mouse_accel,
                        on_set_telemetry: Self::set_telemetry,
                        on_set_defender: Self::set_defender_realtime,
                        on_toggle_bloatware: Self::toggle_bloatware,
                        on_select_all_bloatware: Self::select_all_bloatware,
                        on_clear_bloatware: Self::clear_bloatware,
                        on_remove_bloatware: Self::confirm_remove_bloatware,
                        on_toggle_select_tweak: Self::toggle_select_tweak,
                        on_toggle_select_all_tweaks: Self::toggle_select_all_tweaks,
                    },
                ));
            }

            if step_elements.is_empty() {
                step_elements.push(
                    div()
                        .w_full()
                        .p_6()
                        .rounded(px(2.0))
                        .bg(Palette::surface())
                        .border_1()
                        .border_color(Palette::border())
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_sm()
                                .text_color(Palette::text_muted())
                                .child("No se encontraron programas ni tweaks que coincidan con tu búsqueda."),
                        )
                        .child(
                            Button::new("btn-clear-empty-search")
                                .outline()
                                .label("Limpiar búsqueda y filtro")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.clear_search_and_filter(window, cx);
                                })),
                        )
                        .into_any_element(),
                );
            }

            let gpu_label = match self.gpu {
                GpuVendor::Unknown => "GPU no detectada".to_string(),
                v => format!("GPU: {}", v.label()),
            };

            let status_bar = {
                let queue_len = self.install_queue.len();
                let left_and_progress = if let Some(act) = &self.current_activity {
                    let phase_text = match &act.detail {
                        Some(d) if !compact && !d.is_empty() => {
                            format!("{} {} ({})", act.phase.verb_es(), act.item_name, d)
                        }
                        _ => format!("{} {}...", act.phase.verb_es(), act.item_name),
                    };
                    let pct_text = act
                        .progress
                        .map(|p| format!("{}%", (p * 100.0).round() as u32));
                    let bytes_text = match (act.downloaded_bytes, act.total_bytes) {
                        (dl, Some(tot)) if tot > 0 => Some(format!(
                            "{} / {}",
                            installer::format_bytes(dl),
                            installer::format_bytes(tot)
                        )),
                        (dl, None) if dl > 0 => Some(installer::format_bytes(dl)),
                        _ => None,
                    };
                    let speed_text = act.speed_bps.map(installer::format_speed);

                    let bar_inner = if let Some(p) = act.progress {
                        div()
                            .h_full()
                            .w(relative(p.clamp(0.0, 1.0)))
                            .bg(Palette::accent())
                            .into_any_element()
                    } else {
                        div()
                            .relative()
                            .w_full()
                            .h_full()
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .h_full()
                                    .w(relative(0.36))
                                    .bg(Palette::accent())
                                    .with_animation(
                                        "status-indeterminate",
                                        Animation::new(Duration::from_millis(1100))
                                            .repeat()
                                            .with_easing(ease_in_out),
                                        |el, delta| {
                                            let left = -0.36 + delta * 1.36;
                                            el.left(relative(left))
                                        },
                                    ),
                            )
                            .into_any_element()
                    };

                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .min_w_0()
                                .child(Spinner::new().color(Palette::accent()))
                                .child(
                                    div()
                                        .text_color(Palette::text())
                                        .font_weight(FontWeight::MEDIUM)
                                        .truncate()
                                        .child(phase_text),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .flex_shrink_0()
                                .when(!compact, |d| {
                                    d.child(
                                        div()
                                            .w(px(140.0))
                                            .h(px(5.0))
                                            .rounded_none()
                                            .bg(Palette::chip_bg())
                                            .border_1()
                                            .border_color(Palette::border())
                                            .overflow_hidden()
                                            .child(bar_inner),
                                    )
                                })
                                .when_some(pct_text, |d, t| {
                                    d.child(div().text_color(Palette::text()).child(t))
                                })
                                .when(!compact, |d| {
                                    d.when_some(bytes_text, |d, t| {
                                        d.child(div().text_color(Palette::text_muted()).child(t))
                                    })
                                })
                                .when_some(speed_text, |d, t| {
                                    d.child(
                                        div()
                                            .text_color(Palette::accent())
                                            .font_weight(FontWeight::MEDIUM)
                                            .child(t),
                                    )
                                })
                                .when(queue_len > 0, |d| {
                                    d.child(
                                        div()
                                            .text_color(Palette::text_subtle())
                                            .child(format!("+{queue_len} en cola")),
                                    )
                                }),
                        )
                        .into_any_element()
                } else if self.scanning {
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_color(Palette::accent())
                                .child(Spinner::new().color(Palette::accent()))
                                .child("Analizando el sistema y programas instalados..."),
                        )
                        .when(!compact, |d| {
                            d.child(div().text_color(Palette::text_subtle()).child(gpu_label))
                        })
                        .into_any_element()
                } else {
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .size(px(7.0))
                                        .rounded_full()
                                        .bg(Palette::success()),
                                )
                                .child(
                                    div()
                                        .text_color(Palette::text_muted())
                                        .child(format!(
                                            "Listo · {completed_steps} de {total_steps} pasos completados"
                                        )),
                                ),
                        )
                        .when(!compact, |d| {
                            d.child(div().text_color(Palette::text_subtle()).child(gpu_label))
                        })
                        .into_any_element()
                };

                div()
                    .h(px(38.0))
                    .px(pad_x)
                    .border_t_1()
                    .border_color(Palette::border())
                    .bg(Palette::header())
                    .flex()
                    .items_center()
                    .text_xs()
                    .child(left_and_progress)
            };

            // Dock flotante animado SETUP con lista scrolleable completa y guiñito integrado
            let setup_dock = if self.selected_entries.is_empty() {
                None
            } else {
                let total_sel = self.selected_entries.len();
                let chip_shadow = vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.50),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(12.0),
                    spread_radius: px(0.0),
                    inset: false,
                }];
                let btn_shadow = vec![BoxShadow {
                    color: hsla(0.0, 0.0, 0.0, 0.60),
                    offset: point(px(0.0), px(6.0)),
                    blur_radius: px(18.0),
                    spread_radius: px(0.0),
                    inset: false,
                }];

                let collapsible_list = if self.setup_list_expanded || self.setup_list_collapsing {
                    let mut chips: Vec<gpui_kit::AnyElement> = Vec::with_capacity(total_sel);
                    for entry in &self.selected_entries {
                        let dot_color = match entry.kind {
                            SelectionKind::App(_) => Palette::accent(),
                            SelectionKind::Tweak(_) | SelectionKind::Bloatware(_) => {
                                Palette::warning()
                            }
                        };
                        let kind_for_rm = entry.kind.clone();
                        let seq = entry.seq;
                        chips.push(
                            div()
                                .w_full()
                                .pl_2p5()
                                .pr_1p5()
                                .py_1()
                                .rounded(px(2.0))
                                .bg(Palette::surface_current())
                                .border_1()
                                .border_color(Palette::border_strong())
                                .shadow(chip_shadow.clone())
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .size(px(7.0))
                                        .rounded_full()
                                        .flex_shrink_0()
                                        .bg(dot_color),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(Palette::text())
                                        .truncate()
                                        .child(entry.label.clone()),
                                )
                                .child(
                                    div()
                                        .id(gpui_kit::SharedString::from(format!("rm-sel-{seq}")))
                                        .p_0p5()
                                        .rounded(px(2.0))
                                        .cursor_pointer()
                                        .hover(|s| s.bg(Palette::surface_hover()))
                                        .child(
                                            Icon::new(IconName::X)
                                                .text_color(Palette::text_subtle()),
                                        )
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.remove_selected_entry(kind_for_rm.clone(), cx);
                                        })),
                                )
                                .with_animation(
                                    gpui_kit::SharedString::from(format!("sel-chip-{seq}")),
                                    Animation::new(Duration::from_millis(240))
                                        .with_easing(ease_out_quint()),
                                    |el, delta| el.opacity(delta).mt(px((1.0 - delta) * 10.0)),
                                )
                                .into_any_element(),
                        );
                    }

                    let scroll_list = div()
                        .relative()
                        .w_full()
                        .max_h(px(240.0))
                        .overflow_hidden()
                        .child(
                            div()
                                .id("setup-list-scroll")
                                .w_full()
                                .max_h(px(240.0))
                                .overflow_y_scroll()
                                .track_scroll(&self.setup_list_scroll_handle)
                                .child(
                                    div()
                                        .id("setup-list-scroll-content")
                                        .w_full()
                                        .min_h_full()
                                        .on_scroll(cx.listener(|this, ev, window, cx| {
                                            cx.stop_propagation();
                                            this.handle_setup_list_wheel(ev, window, cx);
                                        }))
                                        .flex()
                                        .flex_col()
                                        .gap_1p5()
                                        .children(chips),
                                ),
                        )
                        .child(Scrollbar::vertical(&self.setup_list_scroll_handle));

                    // Chip rojo pastel para limpiar todos los seleccionados
                    let clear_chip = div()
                        .id("btn-setup-clear")
                        .w_full()
                        .pl_2p5()
                        .pr_2()
                        .py_1()
                        .rounded(px(2.0))
                        .cursor_pointer()
                        .bg(Palette::danger_pastel_bg())
                        .hover(|s| s.bg(Palette::danger_pastel_hover()))
                        .border_1()
                        .border_color(Palette::danger_pastel_border())
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            Icon::new(IconName::BrushCleaning)
                                .text_color(Palette::danger_pastel()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(Palette::danger_pastel())
                                .child("Limpiar"),
                        )
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear_all_selections(cx);
                        }));

                    let est_h = (total_sel as f32 * 34.0).min(240.0) + 64.0;
                    let list_inner = div()
                        .w_full()
                        .p_2()
                        .rounded(px(3.0))
                        .bg(Palette::header())
                        .border_1()
                        .border_color(Palette::border_strong())
                        .shadow(btn_shadow.clone())
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(scroll_list)
                        .child(clear_chip);

                    Some(if self.setup_list_collapsing {
                        list_inner.with_animation(
                            gpui_kit::SharedString::from(format!(
                                "setup-list-close-{}",
                                self.setup_list_epoch
                            )),
                            Animation::new(Duration::from_millis(260)).with_easing(ease_in_out),
                            move |el, delta| {
                                let remain = (1.0 - delta).clamp(0.0, 1.0);
                                el.opacity(remain)
                                    .max_h(px((remain * est_h).max(0.0)))
                                    .mt(px(delta * 8.0))
                                    .overflow_hidden()
                            },
                        )
                    } else {
                        list_inner.with_animation(
                            gpui_kit::SharedString::from(format!(
                                "setup-list-open-{}",
                                self.setup_list_epoch
                            )),
                            Animation::new(Duration::from_millis(260))
                                .with_easing(ease_out_quint()),
                            move |el, delta| {
                                let base = el.opacity(delta).mt(px((1.0 - delta) * 8.0));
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

                let toggle_chevron = if self.setup_list_expanded {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronUp
                };

                let mut border_accent_light = Palette::text();
                border_accent_light.a = 0.28;

                Some(
                    div()
                        .id("setup-dock-root")
                        .absolute()
                        .right(px(24.0))
                        .bottom(px(20.0))
                        .w(px(270.0))
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .on_scroll(|_, _, cx| cx.stop_propagation())
                        .when_some(collapsible_list, |this, list| this.child(list))
                        .child(
                            div()
                                .id("btn-floating-setup")
                                .w_full()
                                .rounded(px(3.0))
                                .bg(Palette::accent())
                                .border_1()
                                .border_color(border_accent_light)
                                .shadow(btn_shadow)
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .child(
                                    div()
                                        .id("btn-floating-setup-run")
                                        .flex_1()
                                        .px_3p5()
                                        .py_2p5()
                                        .cursor_pointer()
                                        .hover(|s| s.bg(hsla(0.0, 0.0, 1.0, 0.08)))
                                        .flex()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            div()
                                                .px_1p5()
                                                .py_0p5()
                                                .rounded(px(2.0))
                                                .bg(hsla(0.0, 0.0, 0.0, 0.25))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Palette::text())
                                                .child(format!("{total_sel}")),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(Palette::text())
                                                .child("SETUP"),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.run_selected_setup(cx);
                                        })),
                                )
                                .child(
                                    div()
                                        .id("btn-toggle-setup-list")
                                        .px_3()
                                        .py_2p5()
                                        .border_l_1()
                                        .border_color(border_accent_light)
                                        .cursor_pointer()
                                        .hover(|s| s.bg(hsla(0.0, 0.0, 1.0, 0.14)))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            Icon::new(toggle_chevron).text_color(Palette::text()),
                                        )
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.toggle_setup_list(cx);
                                        })),
                                ),
                        )
                        .with_animation(
                            gpui_kit::SharedString::from(format!(
                                "setup-dock-in-{}",
                                self.setup_dock_epoch
                            )),
                            Animation::new(Duration::from_millis(280))
                                .with_easing(ease_out_quint()),
                            |el, delta| el.opacity(delta).mb(px((delta - 1.0) * 14.0)),
                        ),
                )
            };

            // El listener on_scroll va en el hijo directo de main-scroll para ejecutarse
            // ANTES del paint_scroll_listener interno de GPUI (evita saltos por bloques).
            let scroll_area = div()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(
                    div()
                        .id("main-scroll")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll_handle)
                        .child(
                            div()
                                .id("main-scroll-content")
                                .w_full()
                                .min_h_full()
                                .on_scroll(cx.listener(|this, ev, window, cx| {
                                    cx.stop_propagation();
                                    this.handle_smooth_wheel(ev, window, cx);
                                }))
                                .child(
                                    div()
                                        .w_full()
                                        .max_w(px(980.0))
                                        .mx_auto()
                                        .px(pad_x)
                                        .pt_6()
                                        .pb(px(110.0))
                                        .flex()
                                        .flex_col()
                                        .when_some(self.catalog_warning.clone(), |this, warn| {
                                            this.child(
                                                div()
                                                    .mb_5()
                                                    .px_3p5()
                                                    .py_2p5()
                                                    .rounded(px(2.0))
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
                        ),
                )
                .child(Scrollbar::vertical(&self.scroll_handle))
                .when_some(setup_dock, |this, dock| this.child(dock));

            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(header)
                .child(scroll_area)
                .child(status_bar)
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
