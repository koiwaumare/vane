#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cef_bridge;
mod color_wheel;
mod icons;
mod motion;
mod theme;
mod velements;
mod widgets;

use eframe::egui;
use icons::{
    draw_acoustics_icon, draw_animated_chevron, draw_clock_icon, draw_close_x, draw_code_icon,
    draw_dock_icon_btn,
    draw_download_icon, draw_globe_icon, draw_group_icon, draw_lens_icon, draw_more_dots_icon,
    draw_nav_icon_btn, draw_newtab_icon, draw_next_track_icon, draw_open_tab_icon, draw_pause_icon,
    draw_pip_icon, draw_play_icon, draw_plus_icon, draw_prev_track_icon, draw_private_icon,
    draw_search_icon, draw_settings_icon, draw_shield_icon, draw_sleep_icon, draw_sparkle_icon,
    draw_split_side_icon, draw_star_icon, draw_swap_icon, draw_theme_icon, draw_vane_logo,
    draw_volume_icon, draw_win_caption_btn, DockIcon, NavIcon, SettingsIcon, WinBtn,
};
use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use theme::{css_hex, lerp_color, paint_elevated_pill, swatch_color, tab_group_color};
use vane_core::model::now_secs;
use vane_core::{
    evaluate_command, extract_host, generate_totp, is_vane_url, load_state,
    normalize_input_url_for_veil, normalize_input_url_with_engine, parse_otpauth_uri,
    resolve_quick_search_url,
    load_notes, save_notes_atomic, save_state_atomic, scan_extensions_dir, site_search_label, suspend_idle_tabs, AccentTheme, NoteItem, NotesStore, WindowSurfaceStyle,
    AppStateSnapshot, AudioSpatialMode, BlockedEvent, Bookmark, BookmarkFolder, CommandKind,
    DnsProvider, DownloadEntry, DownloadStatus, ExtensionError, HistoryEntry, LoadedExtension,
    NewsFeedMode, PaneFocus, PasswordEntry, SearchEngine, ShieldConfig, StartupMode, Tab,
    TabGroup, TabGroupColor, ThemeMode, TotpEntry, VElementsDensity, VEngineBackend,
    VEngineRenderMode, VaultData, VeilRegion, VeilSearchEngine, WalletEntry,
    WalletKind,
};
use vane_engine::{
    apply_window_surface_style, capture_window_rect, collect_runtime_process_stats, collect_valid_extension_dirs,
    configure_child_popup_frame,
    configure_fullscreen_window_frame, configure_native_window_frame,
    copy_png_base64_to_clipboard, copy_rgba_to_windows_clipboard, crop_captured_to_png_bytes,
    decode_icon_png_rgba,
    default_cef_runtime_dir, detect_vengine_status, encode_image_as_data_uri,
    focus_native_window, init_windows_app_identity, is_drm_only_host, is_heavy_webapp_host,
    is_vane_process_foreground, load_vault,
    notify_windows_icon_cache_refresh, prepare_cef_dll_directory, set_window_canvas_brush,
    prompt_open_image_file_dialog, prompt_open_pdf_dialog, prompt_pick_extension_folder,
    prompt_save_pdf_dialog, read_cws_id_marker, read_pdf_base64,
    register_windows_pdf_context_menu, save_pdf_from_base64, save_vault, start_native_window_drag,
    discard_staged_extension, finalize_staged_extension,
    start_native_window_resize, uninstall_extension_folder, webview2_runtime_version,
    AdblockUpdateChecker,
    AdblockUpdateStatus, AudioSpectrumCapture, CapturedFrame, CefCursorKind, CefEvent,
    CefFrameUpdate, CefOsrManager, ContentRect, ContextMenuInfo, CwsInstallEvent, CwsInstaller,
    EngineEvent,
    FaviconLoader, FxRatesFetcher, ExtensionCardData, InternalPageData, MediaInfo, NewsFetcher, NewsItem, ResizeEdge,
    SearchSuggester, ShieldCategory, ShieldMode, VColor, VHttpMethod, VNetRequest, VRenderBlock,
    VRenderDocument,
    VRenderMFetcher, VaneEngine, VaneShieldEngine, VeilNetworkConfig, WallpaperPhoto,
    compute_card_grid_layout, compute_hero_flex_layout, eval_repl_snippet, parse_sdk_html,
};

const AI_SIDEBAR_TAB_ID: u64 = u64::MAX - 1;
const GEMINI_URL: &str = "https://gemini.google.com/app";
const GOOGLE_LENS_URL: &str = "https://lens.google.com/";

#[derive(Debug, Clone)]
enum PendingContextAction {
    OpenDevTools(u64),
    OpenUrl { url: String, is_private: bool },
    SplitUrl { tab_id: u64, url: String, is_private: bool },
    OpenInAiPanel(String),
}

#[derive(Debug, Clone)]
struct HoverPreview {
    title: String,
    subtitle: String,
    anchor_y: f32,
    badge: Option<&'static str>,
    tab_id: Option<u64>,
    url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SuggestionOpenMode {
    CurrentTab,
    NewTab,
    SplitView,
    PrivateTab,
    CopyUrl,
}

fn wallpaper_preset_css(id: &str) -> Option<&'static str> {
    match id {
        "preset:nordic_mist" => Some("linear-gradient(155deg, #DDE8F8 0%, #EEF3FA 48%, #E4ECF7 100%)"),
        "preset:cobalt_wave" => Some("radial-gradient(circle at 18% 12%, #60A5FA 0%, #2563EB 44%, #1E3A8A 100%)"),
        "preset:alpine_dusk" => Some("linear-gradient(145deg, #334155 0%, #4338CA 55%, #1E1B4B 100%)"),
        "preset:warm_sand" => Some("linear-gradient(150deg, #FEF3C7 0%, #FDE68A 46%, #FCA5A5 100%)"),
        "preset:midnight_aurora" => Some("radial-gradient(circle at 80% 18%, #0D9488 0%, #0F172A 58%, #020617 100%)"),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SuggestionKind {
    OpenTab,
    Bookmark,
    History,
    SearchQuery,
    LiveSuggest,
}

#[derive(Debug, Clone)]
enum SuggestionAction {
    Navigate(String),
    SwitchTab(u64),
    Search(String),
}

#[derive(Debug, Clone)]
struct SuggestionItem {
    label: String,
    sublabel: String,
    kind: SuggestionKind,
    action: SuggestionAction,
    url: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsSection {
    General,
    Appearance,
    Vault,
    Privacy,
    Media,
    Pdf,
    Downloads,
    Tabs,
    Extensions,
    About,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SplitDropSide {
    Left,
    Right,
}

#[derive(Debug, Clone)]
struct TabDragState {
    tab_id: u64,
    press_pos: egui::Pos2,
    active: bool,
    insert_index: Option<usize>,
    split_target: Option<u64>,
    split_drop_side: Option<SplitDropSide>,
    pin_hover: bool,
}

struct VaneApp {
    app_root: PathBuf,
    state_path: PathBuf,
    extensions_dir: PathBuf,
    state: AppStateSnapshot,
    applied_theme: Option<(ThemeMode, AccentTheme)>,
    window_frame_theme: Option<(ThemeMode, AccentTheme)>,
    url_input: String,
    omnibox_focused: bool,
    focus_omnibox: bool,
    select_omnibox_all: bool,
    rail_tabs_hover: bool,
    rail_tabs_left_at: Option<Instant>,
    rail_more_open: bool,
    grip_press_origin: Option<egui::Pos2>,
    grip_drag_triggered: bool,
    grip_last_click_at: Option<Instant>,
    audio_panel_open: bool,
    top_bar_open: bool,
    top_bar_focused: bool,
    focus_top_bar: bool,
    select_top_bar_all: bool,
    top_bar_left_at: Option<Instant>,
    top_bar_opened_at: Option<Instant>,
    suggester: SearchSuggester,
    suggest_req_seq: u64,
    live_suggestions_query: String,
    live_suggestions: Vec<String>,
    last_suggest_input: String,
    last_suggest_edit_at: Option<Instant>,
    suggest_selected: Option<usize>,
    suggest_dismissed: bool,
    sidebar_addr_rect: egui::Rect,
    more_menu_open: bool,
    more_menu_anchor: Option<egui::Rect>,
    more_menu_opened_at: Option<Instant>,
    more_menu_was_focused: bool,
    canvas_brush_dark: Option<bool>,
    history_popover_open: bool,
    history_query: String,
    focus_history_search: bool,
    downloads_popover_open: bool,
    plugins_popover_open: bool,
    settings_window_open: bool,
    settings_section: SettingsSection,
    settings_search: String,
    download_dir_input: String,
    resizing_sidebar: bool,
    resizing_split: bool,
    resizing_ai_panel: bool,
    ai_panel_url: String,
    pending_ctx_action: Option<PendingContextAction>,
    cached_wallpaper_data_uri: Option<(String, String)>,
    custom_color_rgb: [u8; 3],
    creating_folder: bool,
    focus_folder_input: bool,
    new_folder_name: String,
    creating_group: bool,
    focus_group_input: bool,
    new_group_name: String,
    new_group_color: TabGroupColor,
    dragging_tab: Option<TabDragState>,
    drag_group_target: Option<u64>,
    blur_active_tab: Option<u64>,
    last_viewport_logical_rect: egui::Rect,
    extensions: Vec<LoadedExtension>,
    extension_errors: Vec<ExtensionError>,
    extensions_dirty: bool,
    engine: VaneEngine,
    webview2_version: String,
    last_pane_rect: ContentRect,
    last_root_inner_rect: Option<egui::Rect>,
    last_suspend_check: Instant,
    notice: Option<(String, bool)>,
    notice_shown_at: Option<Instant>,
    notice_expanded: bool,
    download_toast: Option<(u64, Instant)>,
    last_dl_poll: Option<Instant>,
    ext_progress_done_at: Option<Instant>,
    new_block_host: String,
    proxy_input: String,
    favicon_loader: FaviconLoader,
    favicon_textures: HashMap<String, egui::TextureHandle>,
    favicon_requested: BTreeSet<String>,
    tab_media: HashMap<u64, MediaInfo>,
    last_media_tab: Option<u64>,
    context_menu: Option<(u64, ContextMenuInfo, egui::Pos2)>,
    context_menu_opened_at: Option<Instant>,
    context_menu_was_focused: bool,
    tab_action_menu: Option<(u64, egui::Pos2)>,
    tab_action_opened_at: Option<Instant>,
    tab_action_was_focused: bool,
    popover_opened_at: Option<Instant>,
    popover_was_focused: bool,
    quick_search_open: bool,
    quick_search_query: String,
    quick_search_site_scoped: bool,
    quick_search_focus: bool,
    quick_search_selected: Option<usize>,
    quick_search_opened_at: Option<Instant>,
    quick_search_was_focused: bool,
    recently_closed_urls: Vec<String>,
    dirty_internal_tabs: BTreeSet<u64>,
    tab_loading_since: HashMap<u64, Instant>,
    tab_load_retried: BTreeSet<u64>,
    fullscreen_tab: Option<u64>,
    pre_fullscreen_maximized: bool,
    news_fetcher: NewsFetcher,
    news_items: Vec<NewsItem>,
    wallpaper_photos: Vec<WallpaperPhoto>,
    wallpaper_cycle_idx: usize,
    cws_installer: CwsInstaller,
    cws_install_input: String,
    fx_fetcher: FxRatesFetcher,
    fx_rates_usd: Vec<(String, f64)>,
    adblock_checker: AdblockUpdateChecker,
    adblock_status: AdblockUpdateStatus,
    ai_island_open: bool,
    ai_bar_open: bool,
    ai_bar_left_at: Option<Instant>,
    ai_popup_hovered: bool,
    ai_popup_focused: bool,
    acoustics_popover_open: bool,
    acoustics_opened_at: Option<Instant>,
    acoustics_was_focused: bool,
    shield_popover_open: bool,
    shield_opened_at: Option<Instant>,
    shield_was_focused: bool,
    popup_opened_at: HashMap<u64, (Instant, u64)>,
    tab_ram_mb: HashMap<u64, f32>,
    tab_js_heap_mb: HashMap<u64, f32>,
    last_ram_poll: Instant,
    pending_ext_approval: Option<CwsInstallEvent>,
    hover_preview: Option<HoverPreview>,
    hover_preview_key: Option<String>,
    hover_preview_since: Option<Instant>,
    pending_open_pdf: Option<(u64, PathBuf, Instant)>,
    top_bar_popup_focused: bool,
    top_bar_sug_menu: Option<(SuggestionAction, egui::Pos2)>,
    top_bar_sug_menu_opened_at: Option<Instant>,
    top_bar_sug_menu_was_focused: bool,
    ai_island_ctx_title: String,
    ai_island_ctx_url: String,
    ai_island_ctx_snippet: String,
    circle_search_frame: Option<CapturedFrame>,
    circle_search_tex: Option<egui::TextureHandle>,
    circle_search_points: Vec<egui::Pos2>,
    circle_search_selection: Option<(egui::Rect, Vec<u8>, Vec<u8>, u32, u32)>,
    color_target_part: usize,
    tab_last_heartbeat: HashMap<u64, Instant>,
    last_auto_refresh: Instant,
    last_recovery_check: Instant,
    tab_last_recovered: HashMap<u64, Instant>,
    vrenderm_fetcher: VRenderMFetcher,
    native_docs: HashMap<u64, VRenderDocument>,
    native_img_textures: HashMap<String, egui::TextureHandle>,
    native_form_inputs: HashMap<(u64, usize, String), String>,
    native_loading_url: HashMap<u64, String>,
    vjs_console_open: bool,
    vjs_repl_input: String,
    vjs_repl_history: Vec<(String, String, bool)>,
    tab_force_native: BTreeSet<u64>,
    tab_force_compat: BTreeSet<u64>,
    cef_osr: Option<CefOsrManager>,
    cef_textures: HashMap<u64, (egui::TextureHandle, u64)>,
    cef_cursors: HashMap<u64, CefCursorKind>,
    cef_focused_tab: Option<u64>,
    cef_init_error: Option<String>,
    cef_shield: Arc<std::sync::RwLock<VaneShieldEngine>>,
    cef_extensions_restart_needed: bool,
    cef_console_logs: HashMap<u64, Vec<String>>,
    cef_input_states: HashMap<u64, cef_bridge::CefInputState>,
    cef_upload_scratch: Vec<u8>,
    visible_cef_tabs: Vec<u64>,
    pip_tab_id: Option<u64>,
    pip_size: egui::Vec2,
    settings_feedback: Option<(String, Instant)>,
    last_ai_panel_url: String,
    ai_island_hover_at: Option<Instant>,
    pending_lens_post_html: Option<String>,
    pending_gemini_prompt: Option<String>,
    audio_live_level: f32,
    audio_live_bands: [f32; 16],
    audio_smooth_bands: [f32; 28],
    audio_viz: Arc<AudioSpectrumCapture>,
    audio_viz_bands: [f32; 32],
    audio_viz_peaks: [f32; 32],
    audio_viz_active: bool,
    acoustics_stage_tex: Option<egui::TextureHandle>,
    notes_path: PathBuf,
    notes_store: NotesStore,
    surface_style_applied: Option<(WindowSurfaceStyle, bool)>,
    settings_ext_search: String,
    tab_last_used: HashMap<u64, Instant>,
    ext_progress_state: String,
    ext_progress_pct: u32,
    ext_progress_msg: String,
    plugins_search: String,
    ext_icon_textures: HashMap<String, egui::TextureHandle>,
    ext_icon_data_uris: HashMap<String, String>,
    tab_thumbnails: HashMap<u64, egui::TextureHandle>,
    last_thumb_capture_at: Instant,
    ext_check_total: usize,
    ext_check_done: usize,
    ext_check_ok: usize,
    ext_check_fail: usize,
    vault_path: PathBuf,
    vault: VaultData,
    vault_otp_input: String,
    vault_pw_site: String,
    vault_pw_user: String,
    vault_pw_pass: String,
    vault_wallet_label: String,
    vault_wallet_sub: String,
    vault_wallet_val: String,
    devtools_open: bool,
    devtools_tab: usize,
    devtools_size: f32,
    devtools_logs: Vec<(String, String)>,
    devtools_net: Vec<(String, String, u16, u32)>,
    devtools_dom: String,
    devtools_storage: String,
    devtools_source: String,
    devtools_eval_input: String,
    resizing_devtools: bool,
    qr_popup_url: Option<String>,
}

fn resolve_app_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("extensions").exists() {
                return dir.to_path_buf();
            }
            let dir_str = dir.to_string_lossy().to_ascii_lowercase();
            if !dir_str.contains("\\target\\debug")
                && !dir_str.contains("\\target\\release")
                && !dir_str.contains("/target/debug")
                && !dir_str.contains("/target/release")
            {
                return dir.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn resolve_default_download_dir() -> PathBuf {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(profile).join("Downloads");
        if p.exists() {
            return p;
        }
    }
    PathBuf::new()
}

fn effective_download_dir(configured: &str) -> PathBuf {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        resolve_default_download_dir()
    } else {
        PathBuf::from(trimmed)
    }
}

fn select_all_text(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
    let end = text.chars().count();
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(0),
        egui::text::CCursor::new(end),
    )));
    state.store(ctx, id);
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() > max_chars {
        let head: String = text.chars().take(max_chars.saturating_sub(3)).collect();
        format!("{head}...")
    } else {
        text.to_string()
    }
}

fn host_short(url: &str) -> String {
    extract_host(url).unwrap_or_else(|| {
        if is_vane_url(url) {
            "Vane".to_string()
        } else {
            truncate_chars(url, 26)
        }
    })
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}

fn format_relative_time(ts_secs: u64) -> String {
    let now = now_secs();
    let diff = now.saturating_sub(ts_secs);
    if diff < 60 {
        "Just now".to_string()
    } else if diff < 3600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 {
        format!("{}h ago", diff / 3600)
    } else if diff < 172_800 {
        "Yesterday".to_string()
    } else {
        format!("{}d ago", diff / 86_400)
    }
}

fn open_downloaded_file(path: &str) {
    let p = path.trim();
    if p.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe").arg(p).spawn();
    }
}

fn reveal_in_folder(path: &str) {
    let p = path.trim();
    if p.is_empty() {
        return;
    }
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("explorer.exe")
            .arg(format!("/select,{p}"))
            .spawn();
    }
}

fn open_directory_in_explorer(dir: &std::path::Path) {
    #[cfg(windows)]
    {
        if !dir.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(dir);
            let _ = std::process::Command::new("explorer.exe").arg(dir).spawn();
        }
    }
    #[cfg(not(windows))]
    let _ = dir;
}

impl VaneApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let workspace_root = resolve_app_root();
        let state_path = workspace_root.join("vane_state.json");
        let extensions_dir = workspace_root.join("extensions");

        let outcome = load_state(&state_path);
        let mut state = outcome.state;
        for t in &mut state.tabs {
            t.error = None;
        }
        state.sidebar_width = state.sidebar_width.clamp(220.0, 360.0);
        state.split_ratio = state.split_ratio.clamp(0.25, 0.75);
        let notice = outcome.notice.map(|m| (m, outcome.is_error));

        if state.startup_mode == StartupMode::NewTab {
            if let Some(existing) = state
                .tabs
                .iter()
                .find(|t| t.url.eq_ignore_ascii_case("vane://newtab"))
                .map(|t| t.id)
            {
                state.active_tab_id = existing;
                state.split_view.enabled = false;
                state.split_view.focused_pane = PaneFocus::Primary;
            } else {
                let id = state.next_tab_id;
                state.next_tab_id += 1;
                state.tabs.push(Tab::new(id, "vane://newtab".to_string()));
                state.active_tab_id = id;
                state.split_view.enabled = false;
                state.split_view.focused_pane = PaneFocus::Primary;
            }
        }

        let (mut extensions, extension_errors) =
            scan_extensions_dir(&extensions_dir, &state.disabled_extensions);
        sort_extensions_ublock_first(&mut extensions);
        let url_input = state
            .tabs
            .iter()
            .find(|t| t.id == state.active_tab_id)
            .map(|t| t.url.clone())
            .unwrap_or_else(|| "vane://newtab".to_string());

        let ctx_repaint = cc.egui_ctx.clone();
        let repaint_arc: Arc<dyn Fn() + Send + Sync> =
            Arc::new(move || ctx_repaint.request_repaint());
        let suggester = SearchSuggester::new(repaint_arc.clone());
        let favicon_loader = FaviconLoader::new(
            workspace_root.join("profiles").join("favicons"),
            repaint_arc.clone(),
        );
        let news_fetcher = NewsFetcher::new(repaint_arc.clone());
        if state.news_feed_mode != NewsFeedMode::Off {
            news_fetcher.request_refresh_for(&state.news_region, &state.news_category);
        }
        news_fetcher.request_wallpapers();
        let cws_installer = CwsInstaller::new(extensions_dir.clone(), repaint_arc.clone());
        let fx_fetcher = FxRatesFetcher::new(repaint_arc.clone());
        fx_fetcher.request_refresh();
        let adblock_checker = AdblockUpdateChecker::new(repaint_arc);
        let ubol_ver_boot = extensions
            .iter()
            .find(|e| {
                e.id.to_ascii_lowercase().contains("ublock")
                    || e.manifest.name.to_ascii_lowercase().contains("ublock")
            })
            .map(|e| e.manifest.version.clone())
            .unwrap_or_default();
        if state.adblock_auto_update && now_secs().saturating_sub(state.adblock_last_checked_secs) > 86_400 {
            state.adblock_last_checked_secs = now_secs();
            adblock_checker.check_with_auto(ubol_ver_boot, true, extensions_dir.clone());
        }
        let ext_icon_data_uris = build_ext_icon_data_uris(&extensions);
        let vault_path = workspace_root.join("profiles").join("vane_vault.dat");
        let vault = load_vault(&vault_path);
        let notes_path = workspace_root.join("profiles").join("vane_notes.json");
        let notes_store = load_notes(&notes_path);
        let audio_viz = Arc::new(AudioSpectrumCapture::start());
        let mut initial_shield = VaneShieldEngine::new();
        initial_shield.rebuild_from_config(
            state.shield.enabled,
            state.shield_default_mode,
            &state.shield_site_modes,
            &state.shield.custom_blocked_hosts,
            &state.shield_custom_rules,
            &state.shield_cosmetic_rules,
        );
        let cef_shield = Arc::new(std::sync::RwLock::new(initial_shield));
        let enabled_ext_dirs: Vec<PathBuf> = extensions
            .iter()
            .filter(|e| e.enabled)
            .map(|e| e.path.clone())
            .collect();
        let valid_ext_dirs = collect_valid_extension_dirs(&enabled_ext_dirs);
        let initial_veil_cfg = VeilNetworkConfig {
            region: state.veil_region,
            proxy_url: state.veil_proxy_url.clone(),
        };
        let ctx_cef = cc.egui_ctx.clone();
        let initial_dsp_cfg = cef_bridge::build_dsp_config_from_state(&state);
        let (cef_osr, cef_init_error) = if state.engine_backend == VEngineBackend::ChromiumCef {
            match CefOsrManager::new(
                &workspace_root.join("profiles"),
                state.dns_provider,
                &valid_ext_dirs,
                Arc::clone(&cef_shield),
                initial_veil_cfg,
                state.block_ad_popups,
                initial_dsp_cfg,
                Arc::new(move || ctx_cef.request_repaint()),
            ) {
                Ok(mgr) => {
                    mgr.attach_spectrum(Arc::clone(&audio_viz));
                    (Some(mgr), None)
                }
                Err(err) => (None, Some(err)),
            }
        } else {
            (None, None)
        };
        let custom_color_rgb = theme::parse_hex_rgb(&state.custom_accent_hex).unwrap_or([0x25, 0x63, 0xEB]);
        let ctx_engine = cc.egui_ctx.clone();
        let proxy_input = state.proxy_url.clone();
        let mut engine = VaneEngine::new(
            &workspace_root,
            state.dns_provider,
            state.block_third_party_cookies,
            state.enable_drm,
            &state.proxy_url,
            Box::new(move || ctx_engine.request_repaint()),
        );
        engine.sync_extensions(&extensions);
        engine.set_download_dir(effective_download_dir(&state.download_dir));
        engine.set_ask_download_location(state.ask_download_location);
        engine.set_sonic_stage(
            state.audio_boost_pct,
            state.audio_spatial_mode.id(),
            &state.audio_eq_bands,
            state.audio_spatial_width,
            state.audio_ambience,
            state.audio_stage_depth,
            state.audio_tweeter_air,
            state.audio_sub_bass,
            state.audio_lr_balance,
            state.audio_surround_mask,
            state.audio_headphone_mode,
        );

        let webview2_version =
            webview2_runtime_version().unwrap_or_else(|e| format!("Unavailable ({e})"));

        theme::apply_with_custom(&cc.egui_ctx, state.theme, state.accent, &state.custom_accent_hex);
        let applied_theme = Some((state.theme, state.accent));
        let download_dir_input = state.download_dir.clone();

        Self {
            app_root: workspace_root,
            state_path,
            extensions_dir,
            state,
            applied_theme,
            window_frame_theme: None,
            url_input: url_input.clone(),
            omnibox_focused: false,
            focus_omnibox: false,
            select_omnibox_all: false,
            rail_tabs_hover: false,
            rail_tabs_left_at: None,
            rail_more_open: false,
            grip_press_origin: None,
            grip_drag_triggered: false,
            grip_last_click_at: None,
            audio_panel_open: false,
            top_bar_open: false,
            top_bar_focused: false,
            focus_top_bar: false,
            select_top_bar_all: false,
            top_bar_left_at: None,
            top_bar_opened_at: None,
            suggester,
            suggest_req_seq: 0,
            live_suggestions_query: String::new(),
            live_suggestions: Vec::new(),
            last_suggest_input: url_input.clone(),
            last_suggest_edit_at: None,
            suggest_selected: None,
            suggest_dismissed: false,
            sidebar_addr_rect: egui::Rect::NOTHING,
            more_menu_open: false,
            more_menu_anchor: None,
            more_menu_opened_at: None,
            more_menu_was_focused: false,
            canvas_brush_dark: None,
            history_popover_open: false,
            history_query: String::new(),
            focus_history_search: false,
            downloads_popover_open: false,
            plugins_popover_open: false,
            settings_window_open: false,
            settings_section: SettingsSection::General,
            settings_search: String::new(),
            download_dir_input,
            resizing_sidebar: false,
            resizing_split: false,
            resizing_ai_panel: false,
            ai_panel_url: GEMINI_URL.to_string(),
            pending_ctx_action: None,
            cached_wallpaper_data_uri: None,
            custom_color_rgb,
            creating_folder: false,
            focus_folder_input: false,
            new_folder_name: String::new(),
            creating_group: false,
            focus_group_input: false,
            new_group_name: String::new(),
            new_group_color: TabGroupColor::Blue,
            dragging_tab: None,
            drag_group_target: None,
            blur_active_tab: None,
            last_viewport_logical_rect: egui::Rect::from_min_size(
                egui::pos2(260.0, 8.0),
                egui::vec2(1050.0, 804.0),
            ),
            extensions,
            extension_errors,
            extensions_dirty: false,
            engine,
            webview2_version,
            last_pane_rect: ContentRect {
                x: 262,
                y: 8,
                width: 1050,
                height: 804,
            },
            last_root_inner_rect: None,
            last_suspend_check: Instant::now(),
            notice,
            notice_shown_at: None,
            notice_expanded: false,
            download_toast: None,
            last_dl_poll: None,
            ext_progress_done_at: None,
            new_block_host: String::new(),
            proxy_input,
            favicon_loader,
            favicon_textures: HashMap::new(),
            favicon_requested: BTreeSet::new(),
            tab_media: HashMap::new(),
            last_media_tab: None,
            context_menu: None,
            context_menu_opened_at: None,
            context_menu_was_focused: false,
            tab_action_menu: None,
            tab_action_opened_at: None,
            tab_action_was_focused: false,
            popover_opened_at: None,
            popover_was_focused: false,
            quick_search_open: false,
            quick_search_query: String::new(),
            quick_search_site_scoped: true,
            quick_search_focus: false,
            quick_search_selected: None,
            quick_search_opened_at: None,
            quick_search_was_focused: false,
            recently_closed_urls: Vec::new(),
            dirty_internal_tabs: BTreeSet::new(),
            tab_loading_since: HashMap::new(),
            tab_load_retried: BTreeSet::new(),
            fullscreen_tab: None,
            pre_fullscreen_maximized: false,
            news_fetcher,
            news_items: Vec::new(),
            wallpaper_photos: Vec::new(),
            wallpaper_cycle_idx: 0,
            cws_installer,
            cws_install_input: String::new(),
            fx_fetcher,
            fx_rates_usd: Vec::new(),
            adblock_checker,
            adblock_status: AdblockUpdateStatus::default(),
            ai_island_open: false,
            ai_bar_open: false,
            ai_bar_left_at: None,
            ai_popup_hovered: false,
            ai_popup_focused: false,
            acoustics_popover_open: false,
            acoustics_opened_at: None,
            acoustics_was_focused: false,
            shield_popover_open: false,
            shield_opened_at: None,
            shield_was_focused: false,
            popup_opened_at: HashMap::new(),
            tab_ram_mb: HashMap::new(),
            tab_js_heap_mb: HashMap::new(),
            last_ram_poll: Instant::now(),
            pending_ext_approval: None,
            hover_preview: None,
            hover_preview_key: None,
            hover_preview_since: None,
            pending_open_pdf: None,
            top_bar_popup_focused: false,
            top_bar_sug_menu: None,
            top_bar_sug_menu_opened_at: None,
            top_bar_sug_menu_was_focused: false,
            ai_island_ctx_title: String::new(),
            ai_island_ctx_url: String::new(),
            ai_island_ctx_snippet: String::new(),
            circle_search_frame: None,
            circle_search_tex: None,
            circle_search_points: Vec::new(),
            circle_search_selection: None,
            color_target_part: 0,
            tab_last_heartbeat: HashMap::new(),
            last_auto_refresh: Instant::now(),
            last_recovery_check: Instant::now(),
            tab_last_recovered: HashMap::new(),
            vrenderm_fetcher: VRenderMFetcher::new(),
            native_docs: HashMap::new(),
            native_img_textures: HashMap::new(),
            native_form_inputs: HashMap::new(),
            native_loading_url: HashMap::new(),
            vjs_console_open: false,
            vjs_repl_input: String::new(),
            vjs_repl_history: Vec::new(),
            tab_force_native: BTreeSet::new(),
            tab_force_compat: BTreeSet::new(),
            cef_osr,
            cef_textures: HashMap::new(),
            cef_cursors: HashMap::new(),
            cef_focused_tab: None,
            cef_init_error,
            cef_shield,
            cef_extensions_restart_needed: false,
            cef_console_logs: HashMap::new(),
            cef_input_states: HashMap::new(),
            cef_upload_scratch: Vec::with_capacity(1920 * 1080 * 4),
            visible_cef_tabs: Vec::new(),
            pip_tab_id: None,
            pip_size: egui::vec2(416.0, 234.0),
            settings_feedback: None,
            last_ai_panel_url: GEMINI_URL.to_string(),
            ai_island_hover_at: None,
            pending_lens_post_html: None,
            pending_gemini_prompt: None,
            audio_live_level: 0.0,
            audio_live_bands: [0.0; 16],
            audio_smooth_bands: [0.0; 28],
            audio_viz,
            audio_viz_bands: [0.0; 32],
            audio_viz_peaks: [0.0; 32],
            audio_viz_active: false,
            acoustics_stage_tex: None,
            notes_path,
            notes_store,
            surface_style_applied: None,
            settings_ext_search: String::new(),
            tab_last_used: HashMap::new(),
            ext_progress_state: String::new(),
            ext_progress_pct: 0,
            ext_progress_msg: String::new(),
            plugins_search: String::new(),
            ext_icon_textures: HashMap::new(),
            ext_icon_data_uris,
            tab_thumbnails: HashMap::new(),
            last_thumb_capture_at: Instant::now(),
            ext_check_total: 0,
            ext_check_done: 0,
            ext_check_ok: 0,
            ext_check_fail: 0,
            vault_path,
            vault,
            vault_otp_input: String::new(),
            vault_pw_site: String::new(),
            vault_pw_user: String::new(),
            vault_pw_pass: String::new(),
            vault_wallet_label: String::new(),
            vault_wallet_sub: String::new(),
            vault_wallet_val: String::new(),
            devtools_open: false,
            devtools_tab: 0,
            devtools_size: 460.0,
            devtools_logs: Vec::new(),
            devtools_net: Vec::new(),
            devtools_dom: String::new(),
            devtools_storage: String::new(),
            devtools_source: String::new(),
            devtools_eval_input: String::new(),
            resizing_devtools: false,
            qr_popup_url: None,
        }
    }

    fn persist(&mut self) {
        if let Err(err) = save_state_atomic(&self.state_path, &self.state) {
            self.set_notice(err, true);
        }
    }

    fn push_ext_progress(&mut self, state: &str, pct: u32, msg: &str) {
        self.ext_progress_state = state.to_string();
        self.ext_progress_pct = pct.min(100);
        self.ext_progress_msg = msg.to_string();
        if state == "done" {
            self.ext_progress_done_at = Some(Instant::now());
        } else {
            self.ext_progress_done_at = None;
        }
        let st_js = serde_json::to_string(state).unwrap_or_else(|_| "\"working\"".to_string());
        let msg_js = serde_json::to_string(msg).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!(
            "if(window.__vaneExtProgress)window.__vaneExtProgress({st_js}, {pct}, {msg_js});"
        );
        for t in &self.state.tabs {
            if t.url.eq_ignore_ascii_case("vane://extensions") && self.engine.has_tab(t.id) {
                self.engine.eval_js(t.id, &script);
            }
        }
    }

    fn capture_tab_thumbnail(&mut self, tab_id: u64, ctx: &egui::Context, frame: &eframe::Frame) {
        if !self.state.enable_tab_previews || self.hover_preview.is_some() {
            return;
        }
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let t_url = self.state.tabs[idx].url.clone();
        if self.state.tabs[idx].is_private || is_vane_url(&t_url) || !self.engine.has_tab(tab_id) {
            return;
        }
        let vp = self.last_viewport_logical_rect;
        if vp.width() < 240.0 || vp.height() < 160.0 {
            return;
        }
        let ppp = ctx.pixels_per_point();
        let rect = ContentRect::from_logical(vp.min.x, vp.min.y, vp.width(), vp.height(), ppp);
        let Ok(cap) = capture_window_rect(frame, rect) else {
            return;
        };
        if cap.width < 16 || cap.height < 16 {
            return;
        }
        let tw: usize = 248;
        let th: usize = 136;
        let mut rgba = vec![255u8; tw * th * 4];
        let sw = cap.width as usize;
        let sh = cap.height as usize;
        for y in 0..th {
            let sy = (y * sh / th).min(sh - 1);
            for x in 0..tw {
                let sx = (x * sw / tw).min(sw - 1);
                let si = (sy * sw + sx) * 4;
                let di = (y * tw + x) * 4;
                if si + 3 < cap.rgba.len() {
                    rgba[di] = cap.rgba[si];
                    rgba[di + 1] = cap.rgba[si + 1];
                    rgba[di + 2] = cap.rgba[si + 2];
                    rgba[di + 3] = 255;
                }
            }
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([tw, th], &rgba);
        let tex = ctx.load_texture(format!("tab_thumb_{tab_id}"), img, egui::TextureOptions::LINEAR);
        self.tab_thumbnails.insert(tab_id, tex);
    }

    fn sync_sonic_all(&self) {
        self.engine.set_sonic_stage(
            self.state.audio_boost_pct,
            self.state.audio_spatial_mode.id(),
            &self.state.audio_eq_bands,
            self.state.audio_spatial_width,
            self.state.audio_ambience,
            self.state.audio_stage_depth,
            self.state.audio_tweeter_air,
            self.state.audio_sub_bass,
            self.state.audio_lr_balance,
            self.state.audio_surround_mask,
            self.state.audio_headphone_mode,
        );
        if let Some(ref cef) = self.cef_osr {
            cef.update_dsp_config(cef_bridge::build_dsp_config_from_state(&self.state));
        }
    }

    fn sync_sonic_tab(&self, tab_id: u64) {
        self.engine.set_sonic_stage_tab(
            tab_id,
            self.state.audio_boost_pct,
            self.state.audio_spatial_mode.id(),
            &self.state.audio_eq_bands,
            self.state.audio_spatial_width,
            self.state.audio_ambience,
            self.state.audio_stage_depth,
            self.state.audio_tweeter_air,
            self.state.audio_sub_bass,
            self.state.audio_lr_balance,
            self.state.audio_surround_mask,
            self.state.audio_headphone_mode,
        );
        if let Some(ref cef) = self.cef_osr {
            cef.update_dsp_config(cef_bridge::build_dsp_config_from_state(&self.state));
        }
    }

    fn maybe_trigger_auto_pip(&mut self, prev_id: u64, next_id: u64) {
        if prev_id != next_id && self.state.auto_pip_on_switch {
            let enter = self
                .tab_media
                .get(&prev_id)
                .is_some_and(|m| m.playing && m.has_video && !m.in_pip);
            if enter {
                self.media_enter_pip(prev_id);
            }
        }
    }

    fn uninstall_extension_clean(&mut self, ext_id: &str) {
        let clean = ext_id.trim().to_string();
        match uninstall_extension_folder(&self.extensions_dir, &clean) {
            Ok(()) => {
                self.state.disabled_extensions.remove(&clean);
                self.state.pinned_extension_ids.retain(|x| !x.eq_ignore_ascii_case(&clean));
                self.ext_icon_textures.remove(&clean);
                self.ext_icon_data_uris.remove(&clean);
                self.rescan_extensions();
                self.engine.invalidate_extension_contexts();
                self.engine.sync_extensions(&self.extensions);
                self.extensions_dirty = true;
                if self.cef_osr.is_some() {
                    self.cef_extensions_restart_needed = true;
                    self.set_notice("Extension removed. Restart Vane to unload from vEngine OSR.", false);
                } else {
                    self.set_notice("Extension removed smoothly. Reload tabs to apply.", false);
                }
                self.refresh_open_internal_tabs();
                self.persist();
            }
            Err(e) => self.set_notice(e, true),
        }
    }

    fn set_settings_feedback(&mut self, msg: impl Into<String>) {
        self.settings_feedback = Some((msg.into(), Instant::now()));
    }

    fn should_render_native(&self, tab_id: u64, url: &str) -> bool {
        let lower = url.trim().to_ascii_lowercase();
        if is_vane_url(&lower)
            || lower.starts_with("chrome-extension://")
            || lower.starts_with("about:")
            || lower.starts_with("file:")
            || lower.is_empty()
        {
            return false;
        }
        if self.cef_osr.is_some() {
            return false;
        }
        if self.tab_force_native.contains(&tab_id) {
            return true;
        }
        if self.state.engine_backend == VEngineBackend::WebView2 {
            return false;
        }
        if self.tab_force_compat.contains(&tab_id) {
            return false;
        }
        match self.state.vengine_render_mode {
            VEngineRenderMode::HybridMigration => false,
            VEngineRenderMode::NativeFirst => !is_heavy_webapp_host(url),
            VEngineRenderMode::StandaloneVRenderM => true,
        }
    }

    fn should_render_cef_osr(&self, tab_id: u64, url: &str) -> bool {
        if self.state.engine_backend != VEngineBackend::ChromiumCef || self.cef_osr.is_none() {
            return false;
        }
        let lower = url.trim().to_ascii_lowercase();
        if is_vane_url(url)
            || lower.starts_with("about:")
            || lower.starts_with("file:")
            || lower.is_empty()
        {
            return false;
        }
        if lower.starts_with("chrome-extension:") {
            return true;
        }
        if self.tab_force_compat.contains(&tab_id) {
            return false;
        }
        match self.state.vengine_render_mode {
            VEngineRenderMode::StandaloneVRenderM => true,
            VEngineRenderMode::HybridMigration | VEngineRenderMode::NativeFirst => {
                !is_drm_only_host(url)
            }
        }
    }

    fn sync_vane_shield_engine(&self) {
        if let Ok(mut g) = self.cef_shield.write() {
            g.rebuild_from_config(
                self.state.shield.enabled,
                self.state.shield_default_mode,
                &self.state.shield_site_modes,
                &self.state.shield.custom_blocked_hosts,
                &self.state.shield_custom_rules,
                &self.state.shield_cosmetic_rules,
            );
        }
        if let Some(ref cef) = self.cef_osr {
            cef.set_block_popups(self.state.block_ad_popups);
        }
    }

    fn sync_cef_shield_flags(&self) {
        self.sync_vane_shield_engine();
    }

    fn sync_veil_config(&self) {
        if let Some(ref cef) = self.cef_osr {
            cef.update_veil_config(VeilNetworkConfig {
                region: self.state.veil_region,
                proxy_url: self.state.veil_proxy_url.clone(),
            });
        }
    }

    fn poll_cef_events(&mut self, ctx: &egui::Context) {
        let events: Vec<CefEvent> = match self.cef_osr.as_ref() {
            Some(cef) => cef.poll_events(),
            None => return,
        };
        if events.is_empty() {
            return;
        }
        let focused = self.focused_tab_id();
        for ev in events {
            match ev {
                CefEvent::TitleChanged { tab_id, title } => {
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].title = title.clone();
                        let u = self.state.tabs[idx].url.clone();
                        let priv_tab = self.state.tabs[idx].is_private;
                        if !priv_tab && !u.is_empty() {
                            self.record_history(&u, Some(&title));
                        }
                    }
                    ctx.request_repaint();
                }
                CefEvent::UrlChanged { tab_id, url } => {
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].url = url.clone();
                        let priv_tab = self.state.tabs[idx].is_private;
                        let title = self.state.tabs[idx].title.clone();
                        if !priv_tab && !is_vane_url(&url) {
                            self.record_history(&url, Some(&title));
                        }
                    }
                    if tab_id == focused && !self.omnibox_focused {
                        self.url_input = url;
                    }
                    ctx.request_repaint();
                }
                CefEvent::FaviconChanged { tab_id, urls: _ } => {
                    if let Some(host) = self
                        .tab_index(tab_id)
                        .and_then(|i| extract_host(&self.state.tabs[i].url))
                    {
                        self.favicon_loader.request(&host);
                    }
                }
                CefEvent::CursorChanged { tab_id, cursor } => {
                    self.cef_cursors.insert(tab_id, cursor);
                }
                CefEvent::LoadProgress { tab_id, progress } => {
                    self.tab_last_heartbeat.insert(tab_id, Instant::now());
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].loading = progress < 0.99;
                    }
                }
                CefEvent::LoadingState {
                    tab_id,
                    is_loading,
                    can_go_back: _,
                    can_go_forward: _,
                } => {
                    self.tab_last_heartbeat.insert(tab_id, Instant::now());
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].loading = is_loading;
                    }
                    ctx.request_repaint();
                }
                CefEvent::ConsoleMessage {
                    tab_id,
                    level,
                    message,
                    source: _,
                    line,
                } => {
                    let entry = self.cef_console_logs.entry(tab_id).or_default();
                    entry.push(format!("[{level}:{line}] {message}"));
                    if entry.len() > 120 {
                        entry.remove(0);
                    }
                }
                CefEvent::Blocked {
                    tab_id,
                    site_host,
                    url: _,
                    host,
                    rule,
                    category,
                } => {
                    let site_key = if !site_host.trim().is_empty() {
                        site_host.trim().to_ascii_lowercase()
                    } else {
                        self.tab_index(tab_id)
                            .and_then(|i| extract_host(&self.state.tabs[i].url))
                            .unwrap_or_else(|| "web".to_string())
                            .to_ascii_lowercase()
                    };
                    let entry = self
                        .state
                        .shield_site_stats
                        .entry(site_key)
                        .or_insert([0; 4]);
                    let ci = category.stat_index().min(3);
                    entry[ci] = entry[ci].saturating_add(1);
                    let cat_tag = match category {
                        ShieldCategory::Ads => "Ads",
                        ShieldCategory::Trackers => "Tracker",
                        ShieldCategory::Popups => "Popup",
                        ShieldCategory::Custom => "Custom",
                    };
                    let label = if host.is_empty() {
                        format!("[{cat_tag}] {rule}")
                    } else {
                        format!("[{cat_tag}] {host} ({rule})")
                    };
                    self.record_blocked(tab_id, label);
                }
                CefEvent::ElementPicked { tab_id, selector } => {
                    let sel = selector.trim().to_string();
                    if !sel.is_empty() {
                        let host = self
                            .tab_index(tab_id)
                            .and_then(|i| extract_host(&self.state.tabs[i].url))
                            .unwrap_or_default()
                            .to_ascii_lowercase();
                        if !host.is_empty() {
                            let list = self
                                .state
                                .shield_cosmetic_rules
                                .entry(host.clone())
                                .or_default();
                            if !list.contains(&sel) {
                                list.push(sel.clone());
                            }
                            let all_for_host = list.clone();
                            self.sync_vane_shield_engine();
                            if let Some(ref cef) = self.cef_osr {
                                let escaped = sel.replace('\\', "\\\\").replace('\'', "\\'");
                                cef.exec_js(
                                    tab_id,
                                    &format!("(function(){{var s=document.createElement('style');s.textContent='{escaped}{{display:none!important;}}';document.head.appendChild(s);}})();"),
                                );
                            } else {
                                self.engine.inject_cosmetic_rules(tab_id, &all_for_host);
                            }
                            self.persist();
                            self.refresh_open_internal_tabs();
                            self.set_notice(format!("Vane Shield hid element on {host}"), false);
                        }
                    }
                    ctx.request_repaint();
                }
                CefEvent::OpenNewTab { url } => {
                    let is_priv = self
                        .tab_index(focused)
                        .is_some_and(|i| self.state.tabs[i].is_private);
                    let _ = self.open_new_tab_with_privacy(&url, true, is_priv);
                    ctx.request_repaint();
                }
                CefEvent::MediaState { tab_id, playing } => {
                    let meta = if playing {
                        self.tab_index(tab_id).map(|idx| {
                            (
                                self.state.tabs[idx].title.clone(),
                                extract_host(&self.state.tabs[idx].url).unwrap_or_default(),
                            )
                        })
                    } else {
                        None
                    };
                    let entry = self.tab_media.entry(tab_id).or_default();
                    entry.playing = playing;
                    entry.active = playing;
                    if let Some((title, artist)) = meta {
                        if entry.title.is_empty() {
                            entry.title = title;
                        }
                        if entry.artist.is_empty() {
                            entry.artist = artist;
                        }
                        self.last_media_tab = Some(tab_id);
                    }
                    ctx.request_repaint();
                }
                CefEvent::MediaMeta {
                    tab_id,
                    playing,
                    has_video,
                    muted,
                    current_time,
                    duration,
                    title,
                    artist,
                } => {
                    let in_pip = self.pip_tab_id == Some(tab_id);
                    let entry = self.tab_media.entry(tab_id).or_default();
                    entry.playing = playing;
                    entry.active = playing || has_video || duration > 0.0 || in_pip;
                    entry.has_video = has_video;
                    entry.muted = muted;
                    entry.current_time = current_time;
                    entry.duration = duration;
                    entry.in_pip = in_pip;
                    if !title.is_empty() {
                        entry.title = title;
                    }
                    if !artist.is_empty() {
                        entry.artist = artist;
                    }
                    if playing {
                        self.last_media_tab = Some(tab_id);
                    }
                    ctx.request_repaint();
                }
                CefEvent::ContextMenu {
                    tab_id,
                    x,
                    y,
                    link_url,
                    src_url,
                    selection_text,
                    is_editable,
                    page_url,
                } => {
                    let screen_pos = ctx
                        .input(|i| i.pointer.latest_pos())
                        .unwrap_or_else(|| egui::pos2(x as f32, y as f32));
                    let info = ContextMenuInfo {
                        x: screen_pos.x,
                        y: screen_pos.y,
                        link_url,
                        img_url: src_url,
                        selected_text: selection_text,
                        is_editable,
                        can_back: true,
                        can_forward: true,
                        page_url,
                    };
                    self.context_menu = Some((tab_id, info, screen_pos));
                    self.context_menu_opened_at = Some(Instant::now());
                    self.context_menu_was_focused = false;
                    ctx.request_repaint();
                }
                CefEvent::DownloadUpdated {
                    id: _,
                    url,
                    suggested_name,
                    full_path,
                    received_bytes,
                    total_bytes,
                    is_complete,
                    is_canceled,
                } => {
                    if let Some(existing) = self.state.downloads.iter_mut().find(|d| d.url == url) {
                        existing.received_bytes = received_bytes;
                        existing.total_bytes = total_bytes;
                        existing.size_bytes = received_bytes.max(total_bytes);
                        if !full_path.is_empty() {
                            existing.path = full_path;
                        }
                        if is_complete {
                            existing.status = DownloadStatus::Completed;
                        } else if is_canceled {
                            existing.status = DownloadStatus::Failed;
                        }
                        self.download_toast = Some((existing.id, Instant::now()));
                    } else {
                        let entry_id = self.state.next_download_id;
                        self.state.next_download_id += 1;
                        self.state.downloads.insert(
                            0,
                            DownloadEntry {
                                id: entry_id,
                                filename: if suggested_name.is_empty() {
                                    "download".to_string()
                                } else {
                                    suggested_name
                                },
                                url,
                                path: full_path,
                                timestamp_secs: now_secs(),
                                status: if is_complete {
                                    DownloadStatus::Completed
                                } else if is_canceled {
                                    DownloadStatus::Failed
                                } else {
                                    DownloadStatus::InProgress
                                },
                                size_bytes: received_bytes.max(total_bytes),
                                received_bytes,
                                total_bytes,
                            },
                        );
                        if self.state.downloads.len() > 120 {
                            self.state.downloads.truncate(120);
                        }
                        self.download_toast = Some((entry_id, Instant::now()));
                    }
                    self.refresh_open_internal_tabs();
                    ctx.request_repaint();
                }
                CefEvent::FullscreenChanged { tab_id, fullscreen } => {
                    if fullscreen {
                        if self.fullscreen_tab.is_none() {
                            self.pre_fullscreen_maximized =
                                ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        }
                        self.fullscreen_tab = Some(tab_id);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                    } else if self.fullscreen_tab == Some(tab_id) {
                        self.fullscreen_tab = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                        if self.pre_fullscreen_maximized {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                        }
                        self.window_frame_theme = None;
                    }
                    ctx.request_repaint();
                }
                CefEvent::BrowserClosed { tab_id } => {
                    self.cef_textures.remove(&tab_id);
                    self.cef_cursors.remove(&tab_id);
                    self.cef_input_states.remove(&tab_id);
                }
            }
        }
    }

    fn native_tab_count(&self) -> usize {
        if self.cef_osr.is_some() {
            return self
                .state
                .tabs
                .iter()
                .filter(|t| self.should_render_cef_osr(t.id, &t.url))
                .count();
        }
        self.state
            .tabs
            .iter()
            .filter(|t| self.should_render_native(t.id, &t.url))
            .count()
    }

    fn auto_group_tabs_by_domain(&mut self) -> usize {
        use std::collections::BTreeMap;
        let mut by_host: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for t in &self.state.tabs {
            if is_vane_url(&t.url) || t.group_id.is_some() || t.is_private {
                continue;
            }
            let host = host_short(&t.url);
            if host.is_empty() || host == "vane" || host == "about" {
                continue;
            }
            let key = host.strip_prefix("www.").unwrap_or(&host).to_string();
            by_host.entry(key).or_default().push(t.id);
        }
        let mut grouped_tabs = 0usize;
        let mut created = 0usize;
        let mut color_idx = self.state.tab_groups.len();
        for (domain, tab_ids) in by_host {
            if tab_ids.len() < 2 {
                continue;
            }
            let label = domain.split('.').next().unwrap_or(&domain);
            let mut chs = label.chars();
            let nice = match chs.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + chs.as_str(),
                None => domain.clone(),
            };
            let existing_gid = self.state.tab_groups.iter().find(|g| g.name.eq_ignore_ascii_case(&nice)).map(|g| g.id);
            let gid = if let Some(id) = existing_gid {
                id
            } else {
                let id = self.state.next_tab_group_id;
                self.state.next_tab_group_id += 1;
                let color = TabGroupColor::ALL[color_idx % TabGroupColor::ALL.len()];
                color_idx += 1;
                self.state.tab_groups.push(TabGroup { id, name: nice, color, collapsed: false });
                created += 1;
                id
            };
            for tid in tab_ids {
                if let Some(idx) = self.tab_index(tid) {
                    self.state.tabs[idx].group_id = Some(gid);
                    grouped_tabs += 1;
                }
            }
        }
        grouped_tabs += self.apply_auto_group_rules_to_all_tabs();
        if grouped_tabs > 0 {
            let msg = if created > 0 {
                format!("Auto-grouped {grouped_tabs} tab(s) ({created} new group(s)).")
            } else {
                format!("Auto-grouped {grouped_tabs} tab(s) into matching groups.")
            };
            self.set_notice(msg, false);
            self.persist();
        } else {
            self.set_notice("No ungrouped web tabs matched a domain or rule.", false);
        }
        grouped_tabs
    }

    fn apply_auto_group_rules_to_all_tabs(&mut self) -> usize {
        let ids: Vec<u64> = self
            .state
            .tabs
            .iter()
            .filter(|t| !t.is_private && t.group_id.is_none() && !is_vane_url(&t.url))
            .map(|t| t.id)
            .collect();
        let mut count = 0usize;
        for tid in ids {
            if self.auto_group_tab_by_rules_inner(tid) {
                count += 1;
            }
        }
        if count > 0 {
            self.persist();
        }
        count
    }

    fn set_notice(&mut self, msg: impl Into<String>, is_error: bool) {
        self.notice = Some((msg.into(), is_error));
        self.notice_shown_at = Some(Instant::now());
        self.notice_expanded = false;
    }

    fn set_custom_part_color(&mut self, ctx: &egui::Context, part: &str, hex: &str) {
        let is_reset = hex.eq_ignore_ascii_case("reset") || hex.trim().is_empty();
        let cleaned = if is_reset {
            String::new()
        } else if let Some(rgb) = theme::parse_hex_rgb(hex) {
            if part == "accent" {
                self.custom_color_rgb = rgb;
            }
            format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2])
        } else {
            return;
        };
        match part {
            "accent" => self.state.custom_accent_hex = cleaned,
            "sidebar" => self.state.custom_sidebar_hex = cleaned,
            "tab" => self.state.custom_tab_hex = cleaned,
            "handle" => self.state.custom_handle_hex = cleaned,
            _ => return,
        }
        theme::apply_with_custom(ctx, self.state.theme, self.state.accent, &self.state.custom_accent_hex);
        self.applied_theme = Some((self.state.theme, self.state.accent));
        self.window_frame_theme = None;
        self.refresh_open_internal_tabs();
        self.persist();
    }

    fn start_circle_to_search(&mut self, frame: &eframe::Frame, ctx: &egui::Context) {
        self.ai_island_open = false;
        self.close_transient_overlays();
        match capture_window_rect(frame, self.last_pane_rect) {
            Ok(captured) => {
                let img = egui::ColorImage::from_rgba_unmultiplied(
                    [captured.width as usize, captured.height as usize],
                    &captured.rgba,
                );
                let tex = ctx.load_texture(
                    "vane_circle_search_snapshot",
                    img,
                    egui::TextureOptions::LINEAR,
                );
                self.circle_search_tex = Some(tex);
                self.circle_search_frame = Some(captured);
                self.circle_search_points.clear();
                self.circle_search_selection = None;
            }
            Err(e) => {
                self.set_notice(format!("Circle to Search capture failed: {e}"), true);
            }
        }
    }

    fn dark_mode(&self) -> bool {
        self.state.theme == ThemeMode::Ink
    }

    fn set_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.state.theme = mode;
        theme::apply_with_custom(ctx, mode, self.state.accent, &self.state.custom_accent_hex);
        self.applied_theme = Some((mode, self.state.accent));
        self.window_frame_theme = None;
        self.engine.set_dark_mode(mode == ThemeMode::Ink);
        self.refresh_open_internal_tabs();
        self.persist();
    }

    fn ublock_extension_index(&self) -> Option<usize> {
        self.extensions.iter().position(|e| {
            e.id.to_ascii_lowercase().contains("ublock")
                || e.manifest.name.to_ascii_lowercase().contains("ublock")
        })
    }

    fn has_ublock_active(&self) -> bool {
        self.ublock_extension_index()
            .is_some_and(|i| self.extensions[i].enabled)
    }

    fn effective_shield_config(&self) -> ShieldConfig {
        if self.has_ublock_active() {
            ShieldConfig {
                enabled: false,
                custom_blocked_hosts: Vec::new(),
            }
        } else {
            self.state.shield.clone()
        }
    }

    fn poll_and_request_suggestions(&mut self, ctx: &egui::Context) {
        if let Some(res) = self.suggester.poll() {
            if res.request_id == self.suggest_req_seq {
                self.live_suggestions_query = res.query;
                self.live_suggestions = res.items;
            }
        }
        let any_addr_focused = self.omnibox_focused || self.top_bar_focused || self.quick_search_open;
        if !any_addr_focused {
            return;
        }
        let active_query = if self.quick_search_open {
            self.quick_search_query.clone()
        } else {
            self.url_input.clone()
        };
        if active_query != self.last_suggest_input {
            self.last_suggest_input = active_query.clone();
            self.last_suggest_edit_at = Some(Instant::now());
            self.suggest_selected = None;
            self.suggest_dismissed = false;
        }
        if let Some(edited_at) = self.last_suggest_edit_at {
            if edited_at.elapsed() >= Duration::from_millis(160) {
                self.last_suggest_edit_at = None;
                let trimmed = active_query.trim().to_string();
                self.suggest_req_seq = self.suggest_req_seq.wrapping_add(1);
                let focused_private = self
                    .tab_index(self.focused_tab_id())
                    .is_some_and(|i| self.state.tabs[i].is_private);
                if trimmed.len() >= 2 && !focused_private {
                    self.suggester
                        .request(self.suggest_req_seq, self.state.search_engine, trimmed);
                } else {
                    self.live_suggestions_query.clear();
                    self.live_suggestions.clear();
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(60));
            }
        }
    }

    fn collect_suggestions(&self, raw: &str, focused_id: u64) -> Vec<SuggestionItem> {
        let q_trim = raw.trim();
        let q_low = q_trim.to_ascii_lowercase();
        let mut items: Vec<SuggestionItem> = Vec::new();
        let mut seen_urls: BTreeSet<String> = BTreeSet::new();

        if q_trim.is_empty() {
            let focused_private = self
                .tab_index(focused_id)
                .is_some_and(|i| self.state.tabs[i].is_private);
            if !focused_private && self.state.quick_search_show_history {
                let mut seen_hosts: BTreeSet<String> = BTreeSet::new();
                for h in &self.state.history {
                    let url_key = h.url.to_ascii_lowercase();
                    let host_key = host_short(&h.url).to_ascii_lowercase();
                    if seen_hosts.insert(host_key) && seen_urls.insert(url_key) {
                        items.push(SuggestionItem {
                            label: if h.title.trim().is_empty() {
                                host_short(&h.url)
                            } else {
                                h.title.clone()
                            },
                            sublabel: host_short(&h.url),
                            kind: SuggestionKind::History,
                            action: SuggestionAction::Navigate(h.url.clone()),
                            url: Some(h.url.clone()),
                        });
                        if items.len() >= 5 {
                            break;
                        }
                    }
                }
            }
            if items.len() < 7 {
                for bm in &self.state.bookmarks {
                    let key = bm.url.to_ascii_lowercase();
                    if seen_urls.insert(key) {
                        items.push(SuggestionItem {
                            label: bm.title.clone(),
                            sublabel: host_short(&bm.url),
                            kind: SuggestionKind::Bookmark,
                            action: SuggestionAction::Navigate(bm.url.clone()),
                            url: Some(bm.url.clone()),
                        });
                        if items.len() >= 7 {
                            break;
                        }
                    }
                }
            }
            return items;
        }

        let is_url_like = q_low.starts_with("http://")
            || q_low.starts_with("https://")
            || q_low.starts_with("vane://")
            || (!q_trim.contains(' ') && q_trim.contains('.') && !q_trim.ends_with('.'));
        items.push(SuggestionItem {
            label: if is_url_like {
                format!("Go to {q_trim}")
            } else {
                format!("Search {} for \"{}\"", self.state.search_engine.label(), q_trim)
            },
            sublabel: if is_url_like {
                "Open website".to_string()
            } else {
                self.state.search_engine.label().to_string()
            },
            kind: SuggestionKind::SearchQuery,
            action: SuggestionAction::Search(q_trim.to_string()),
            url: if is_url_like { Some(q_trim.to_string()) } else { None },
        });

        let mut tab_hits = 0usize;
        for tab in &self.state.tabs {
            if tab.id == focused_id || is_vane_url(&tab.url) {
                continue;
            }
            let title_low = tab.title.to_ascii_lowercase();
            let url_low = tab.url.to_ascii_lowercase();
            if title_low.contains(&q_low) || url_low.contains(&q_low) {
                if seen_urls.insert(url_low) {
                    items.push(SuggestionItem {
                        label: tab.title.clone(),
                        sublabel: "Switch to tab".to_string(),
                        kind: SuggestionKind::OpenTab,
                        action: SuggestionAction::SwitchTab(tab.id),
                        url: Some(tab.url.clone()),
                    });
                    tab_hits += 1;
                    if tab_hits >= 2 || items.len() >= 7 {
                        break;
                    }
                }
            }
        }

        if items.len() < 7 {
            let mut bm_hits = 0usize;
            for bm in &self.state.bookmarks {
                let title_low = bm.title.to_ascii_lowercase();
                let url_low = bm.url.to_ascii_lowercase();
                if (title_low.contains(&q_low) || url_low.contains(&q_low))
                    && seen_urls.insert(url_low)
                {
                    items.push(SuggestionItem {
                        label: bm.title.clone(),
                        sublabel: host_short(&bm.url),
                        kind: SuggestionKind::Bookmark,
                        action: SuggestionAction::Navigate(bm.url.clone()),
                        url: Some(bm.url.clone()),
                    });
                    bm_hits += 1;
                    if bm_hits >= 2 || items.len() >= 7 {
                        break;
                    }
                }
            }
        }

        if items.len() < 7 {
            let mut prefix_hist: Vec<&HistoryEntry> = Vec::new();
            let mut sub_hist: Vec<&HistoryEntry> = Vec::new();
            for h in &self.state.history {
                let title_low = h.title.to_ascii_lowercase();
                let url_low = h.url.to_ascii_lowercase();
                let host_low = extract_host(&h.url).unwrap_or_default().to_ascii_lowercase();
                if host_low.starts_with(&q_low) || title_low.starts_with(&q_low) {
                    prefix_hist.push(h);
                } else if title_low.contains(&q_low) || url_low.contains(&q_low) {
                    sub_hist.push(h);
                }
            }
            let mut hist_hits = 0usize;
            for h in prefix_hist.into_iter().chain(sub_hist) {
                let key = h.url.to_ascii_lowercase();
                if seen_urls.insert(key) {
                    items.push(SuggestionItem {
                        label: if h.title.trim().is_empty() {
                            host_short(&h.url)
                        } else {
                            h.title.clone()
                        },
                        sublabel: host_short(&h.url),
                        kind: SuggestionKind::History,
                        action: SuggestionAction::Navigate(h.url.clone()),
                        url: Some(h.url.clone()),
                    });
                    hist_hits += 1;
                    if hist_hits >= 3 || items.len() >= 7 {
                        break;
                    }
                }
            }
        }

        if items.len() < 7 && self.live_suggestions_query.eq_ignore_ascii_case(q_trim) {
            for live in &self.live_suggestions {
                if live.eq_ignore_ascii_case(q_trim) {
                    continue;
                }
                items.push(SuggestionItem {
                    label: live.clone(),
                    sublabel: self.state.search_engine.label().to_string(),
                    kind: SuggestionKind::LiveSuggest,
                    action: SuggestionAction::Search(live.clone()),
                    url: None,
                });
                if items.len() >= 7 {
                    break;
                }
            }
        }

        items.truncate(7);
        items
    }

    fn execute_suggestion(
        &mut self,
        focused_id: u64,
        action: SuggestionAction,
        frame: &eframe::Frame,
    ) {
        self.execute_suggestion_mode(focused_id, action, SuggestionOpenMode::CurrentTab, frame);
    }

    fn execute_suggestion_mode(
        &mut self,
        focused_id: u64,
        action: SuggestionAction,
        mode: SuggestionOpenMode,
        frame: &eframe::Frame,
    ) {
        self.suggest_selected = None;
        self.suggest_dismissed = true;
        self.top_bar_open = false;
        self.top_bar_focused = false;
        self.top_bar_popup_focused = false;
        self.top_bar_left_at = None;
        self.top_bar_opened_at = None;
        self.top_bar_sug_menu = None;
        self.omnibox_focused = false;

        let target_url = match &action {
            SuggestionAction::Navigate(u) => Some(u.clone()),
            SuggestionAction::Search(q) => {
                Some(normalize_input_url_with_engine(q, self.state.search_engine))
            }
            SuggestionAction::SwitchTab(tid) => self.tab_index(*tid).map(|i| self.state.tabs[i].url.clone()),
        };

        match mode {
            SuggestionOpenMode::CopyUrl => {
                if let Some(u) = target_url {
                    self.set_notice(format!("Copied: {u}"), false);
                }
            }
            SuggestionOpenMode::NewTab => {
                if let Some(u) = target_url {
                    let nid = self.open_new_tab(&u, true);
                    self.ensure_tab_loaded(nid, frame, self.last_pane_rect);
                }
            }
            SuggestionOpenMode::PrivateTab => {
                if let Some(u) = target_url {
                    let nid = self.open_new_tab_with_privacy(&u, true, true);
                    self.ensure_tab_loaded(nid, frame, self.last_pane_rect);
                }
            }
            SuggestionOpenMode::SplitView => {
                if let Some(u) = target_url {
                    let right_id = match action {
                        SuggestionAction::SwitchTab(tid) if tid != focused_id => tid,
                        _ => self.open_new_tab(&u, false),
                    };
                    self.activate_split_with(focused_id, right_id);
                    self.ensure_tab_loaded(focused_id, frame, self.last_pane_rect);
                    self.ensure_tab_loaded(right_id, frame, self.last_pane_rect);
                }
            }
            SuggestionOpenMode::CurrentTab => match action {
                SuggestionAction::Navigate(url) => {
                    self.navigate_tab(focused_id, &url, frame);
                }
                SuggestionAction::Search(q) => {
                    self.navigate_tab(focused_id, &q, frame);
                }
                SuggestionAction::SwitchTab(tid) => {
                    self.switch_to_tab(tid);
                    self.ensure_tab_loaded(tid, frame, self.last_pane_rect);
                }
            },
        }
    }

    fn set_accent(&mut self, ctx: &egui::Context, accent: AccentTheme) {
        self.state.accent = accent;
        self.state.custom_accent_hex.clear();
        theme::apply_with_custom(ctx, self.state.theme, accent, "");
        self.applied_theme = Some((self.state.theme, accent));
        self.window_frame_theme = None;
        self.refresh_open_internal_tabs();
        self.persist();
    }

    fn set_custom_color_hex(&mut self, ctx: &egui::Context, hex: &str) {
        let trimmed = hex.trim().to_string();
        if let Some(rgb) = theme::parse_hex_rgb(&trimmed) {
            self.custom_color_rgb = rgb;
            self.state.custom_accent_hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
            theme::apply_with_custom(ctx, self.state.theme, self.state.accent, &self.state.custom_accent_hex);
            self.applied_theme = Some((self.state.theme, self.state.accent));
            self.window_frame_theme = None;
            self.refresh_open_internal_tabs();
            self.persist();
        }
    }

    fn resolve_wallpaper_css_and_id(&self) -> (String, String) {
        let wp = self.state.newtab_wallpaper.trim();
        if wp.is_empty() {
            return (String::new(), String::new());
        }
        if let Some(css) = wallpaper_preset_css(wp) {
            return (css.to_string(), wp.to_string());
        }
        if wp.starts_with("https://") || wp.starts_with("http://") {
            return (format!("url('{wp}')"), "custom".to_string());
        }
        if let Some((cached_path, uri)) = &self.cached_wallpaper_data_uri {
            if cached_path == wp {
                return (format!("url('{uri}')"), "custom".to_string());
            }
        }
        if let Some(uri) = encode_image_as_data_uri(std::path::Path::new(wp)) {
            return (format!("url('{uri}')"), "custom".to_string());
        }
        (String::new(), String::new())
    }

    fn toggle_ai_panel(&mut self) {
        if !self.state.enable_vane_ai {
            self.set_notice("Vane AI is turned off in Settings.", false);
            return;
        }
        self.state.ai_panel_open = !self.state.ai_panel_open;
        if !self.state.ai_panel_open {
            // Keep view unloaded only if desired, or let sync_panes hide it instantly.
        }
        self.persist();
    }

    /// Automatic rule-based tab grouping on open/navigation. Matches built-in and
    /// user-configured domain rules first (creating/reusing the named group).
    fn auto_group_tab_by_rules(&mut self, tab_id: u64) {
        if !self.state.auto_group_on_open {
            return;
        }
        let _ = self.auto_group_tab_by_rules_inner(tab_id);
    }

    fn auto_group_tab_by_rules_inner(&mut self, tab_id: u64) -> bool {
        let Some((url, is_private, has_group)) = self
            .tab_index(tab_id)
            .map(|i| {
                let t = &self.state.tabs[i];
                (t.url.clone(), t.is_private, t.group_id.is_some())
            }) else {
            return false;
        };
        if is_private || has_group || is_vane_url(&url) || url.starts_with("chrome-extension://") || url == "about:blank" {
            return false;
        }
        let host = host_short(&url).to_ascii_lowercase();
        let bare = host.strip_prefix("www.").unwrap_or(&host);
        if bare.is_empty() {
            return false;
        }
        let matched = self.state.auto_group_rules.iter().find(|rule| {
            rule.domains.iter().any(|d| {
                let dl = d.trim().to_ascii_lowercase();
                !dl.is_empty() && (bare == dl || bare.ends_with(&format!(".{dl}")))
            })
        }).cloned();
        if let Some(rule) = matched {
            let existing_gid = self.state.tab_groups.iter().find(|g| g.name.eq_ignore_ascii_case(&rule.name)).map(|g| g.id);
            let gid = if let Some(id) = existing_gid {
                id
            } else {
                let id = self.state.next_tab_group_id;
                self.state.next_tab_group_id += 1;
                self.state.tab_groups.push(TabGroup {
                    id,
                    name: rule.name,
                    color: rule.color,
                    collapsed: false,
                });
                id
            };
            if let Some(idx) = self.tab_index(tab_id) {
                self.state.tabs[idx].group_id = Some(gid);
                return true;
            }
        }
        false
    }

    fn refresh_tab_ram_estimates(&mut self) {
        if self.last_ram_poll.elapsed() < Duration::from_secs(3) && !self.tab_ram_mb.is_empty() {
            return;
        }
        self.last_ram_poll = Instant::now();
        let stats = collect_runtime_process_stats();
        let total_child = stats.child_ram_mb.max(0.0);
        let active_ids: Vec<(u64, f32)> = self
            .state
            .tabs
            .iter()
            .filter(|t| !t.suspended)
            .map(|t| {
                let w = if is_vane_url(&t.url) {
                    18.0
                } else {
                    self.tab_js_heap_mb.get(&t.id).copied().unwrap_or(0.0).max(28.0)
                };
                (t.id, w)
            })
            .collect();
        let weight_sum: f32 = active_ids.iter().map(|(_, w)| *w).sum::<f32>().max(1.0);
        self.tab_ram_mb.clear();
        for t in &self.state.tabs {
            if t.suspended {
                self.tab_ram_mb.insert(t.id, 0.0);
            }
        }
        if total_child > 1.0 && !active_ids.is_empty() {
            for (tid, w) in active_ids {
                let share = (total_child * (w / weight_sum)).max(6.0);
                self.tab_ram_mb.insert(tid, share);
            }
        } else {
            for (tid, w) in active_ids {
                self.tab_ram_mb.insert(tid, w);
            }
        }
    }

    fn close_transient_overlays(&mut self) {
        self.more_menu_open = false;
        self.more_menu_opened_at = None;
        self.more_menu_was_focused = false;
        self.rail_more_open = false;
        self.history_popover_open = false;
        self.downloads_popover_open = false;
        self.plugins_popover_open = false;
        self.acoustics_popover_open = false;
        self.acoustics_opened_at = None;
        self.acoustics_was_focused = false;
        self.shield_popover_open = false;
        self.shield_opened_at = None;
        self.shield_was_focused = false;
        self.tab_action_menu = None;
        self.tab_action_opened_at = None;
        self.tab_action_was_focused = false;
        self.popover_opened_at = None;
        self.popover_was_focused = false;
    }

    fn open_quick_search(&mut self) {
        if !self.state.enable_universal_search {
            self.set_notice("Vane Command is turned off in Settings.", false);
            return;
        }
        let cur_url = self
            .tab_index(self.focused_tab_id())
            .map(|i| self.state.tabs[i].url.clone())
            .unwrap_or_else(|| "vane://newtab".to_string());
        self.close_transient_overlays();
        self.top_bar_open = false;
        self.top_bar_focused = false;
        self.context_menu = None;
        self.context_menu_opened_at = None;
        self.context_menu_was_focused = false;
        self.quick_search_open = true;
        self.quick_search_query.clear();
        self.quick_search_site_scoped =
            self.state.quick_search_site_default && site_search_label(&cur_url).is_some();
        self.quick_search_focus = true;
        self.quick_search_selected = None;
        self.quick_search_opened_at = Some(Instant::now());
        self.quick_search_was_focused = false;
    }

    fn media_toggle_play(&mut self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_toggle_play(tab_id);
                if let Some(m) = self.tab_media.get_mut(&tab_id) {
                    m.playing = !m.playing;
                }
                return;
            }
        }
        self.engine.media_toggle_play(tab_id);
    }

    fn media_toggle_mute(&mut self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_toggle_mute(tab_id);
                if let Some(m) = self.tab_media.get_mut(&tab_id) {
                    m.muted = !m.muted;
                }
                return;
            }
        }
        self.engine.media_toggle_mute(tab_id);
    }

    fn media_next(&self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_next(tab_id);
                return;
            }
        }
        self.engine.media_next(tab_id);
    }

    fn media_prev(&self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_prev(tab_id);
                return;
            }
        }
        self.engine.media_prev(tab_id);
    }

    fn media_seek(&mut self, tab_id: u64, ratio: f64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_seek(tab_id, ratio);
                if let Some(m) = self.tab_media.get_mut(&tab_id) {
                    if m.duration > 0.0 {
                        m.current_time = m.duration * ratio.clamp(0.0, 1.0);
                    }
                }
                return;
            }
        }
        self.engine.media_seek(tab_id, ratio);
    }

    fn media_enter_pip(&mut self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                if let Some(old_id) = self.pip_tab_id.replace(tab_id) {
                    if old_id != tab_id {
                        cef.media_set_pip_layout(old_id, false);
                        if let Some(m) = self.tab_media.get_mut(&old_id) {
                            m.in_pip = false;
                        }
                    }
                }
                cef.media_set_pip_layout(tab_id, true);
                let entry = self.tab_media.entry(tab_id).or_default();
                entry.in_pip = true;
                entry.active = true;
                self.last_media_tab = Some(tab_id);
                return;
            }
        }
        self.engine.media_enter_pip(tab_id);
    }

    fn media_exit_pip(&mut self, tab_id: u64) {
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.media_set_pip_layout(tab_id, false);
                if self.pip_tab_id == Some(tab_id) {
                    self.pip_tab_id = None;
                }
                if let Some(m) = self.tab_media.get_mut(&tab_id) {
                    m.in_pip = false;
                }
                return;
            }
        }
        if self.pip_tab_id == Some(tab_id) {
            self.pip_tab_id = None;
        }
        self.engine.media_exit_pip(tab_id);
    }

    fn media_toggle_pip(&mut self, tab_id: u64) {
        if self.pip_tab_id == Some(tab_id) {
            self.media_exit_pip(tab_id);
        } else if self.cef_osr.as_ref().is_some_and(|c| c.has_tab(tab_id)) {
            self.media_enter_pip(tab_id);
        } else {
            self.engine.media_toggle_pip(tab_id);
        }
    }

    fn toggle_pip_active(&mut self) {
        let focused = self.focused_tab_id();
        let target = if self.tab_media.get(&focused).is_some_and(|m| m.has_video) {
            Some(focused)
        } else {
            self.active_media_tab()
                .filter(|(_, m)| m.has_video)
                .map(|(id, _)| id)
                .or(Some(focused))
        };
        if let Some(tid) = target {
            self.media_toggle_pip(tid);
        }
    }

    fn create_tab_group(&mut self, name: String, color: TabGroupColor) -> u64 {
        let id = self.state.next_tab_group_id;
        self.state.next_tab_group_id += 1;
        self.state.tab_groups.push(TabGroup {
            id,
            name,
            color,
            collapsed: false,
        });
        self.persist();
        id
    }

    fn remove_tab_group(&mut self, group_id: u64) {
        self.state.tab_groups.retain(|g| g.id != group_id);
        for t in &mut self.state.tabs {
            if t.group_id == Some(group_id) {
                t.group_id = None;
            }
        }
        self.persist();
    }

    fn cycle_tab(&mut self, delta: isize, frame: &eframe::Frame) {
        let len = self.state.tabs.len();
        if len <= 1 {
            return;
        }
        let cur_id = self.focused_tab_id();
        let cur_idx = self.tab_index(cur_id).unwrap_or(0) as isize;
        let next_idx = (cur_idx + delta).rem_euclid(len as isize) as usize;
        let next_id = self.state.tabs[next_idx].id;
        self.switch_to_tab(next_id);
        self.ensure_tab_loaded(next_id, frame, self.last_pane_rect);
    }

    fn reopen_last_closed_tab(&mut self, frame: &eframe::Frame) {
        if let Some(url) = self.recently_closed_urls.pop() {
            let id = self.open_new_tab(&url, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
    }

    fn toggle_history_popover(&mut self) {
        let next = !self.history_popover_open;
        self.close_transient_overlays();
        self.history_popover_open = next;
        if next {
            self.focus_history_search = true;
            self.popover_opened_at = Some(Instant::now());
            self.popover_was_focused = false;
        }
    }

    fn toggle_downloads_popover(&mut self) {
        let next = !self.downloads_popover_open;
        self.close_transient_overlays();
        self.downloads_popover_open = next;
        if next {
            self.popover_opened_at = Some(Instant::now());
            self.popover_was_focused = false;
        }
    }

    fn toggle_plugins_popover(&mut self) {
        let next = !self.plugins_popover_open;
        self.close_transient_overlays();
        self.plugins_popover_open = next;
        if next {
            self.popover_opened_at = Some(Instant::now());
            self.popover_was_focused = false;
        }
    }

    fn toggle_settings_window(&mut self) {
        let next = !self.settings_window_open;
        self.close_transient_overlays();
        self.settings_window_open = next;
    }

    fn set_drag_blur(&mut self, target: Option<u64>) {
        if self.blur_active_tab == target {
            return;
        }
        if let Some(prev) = self.blur_active_tab.take() {
            self.engine.set_split_drag_blur(prev, false);
        }
        if let Some(next) = target {
            self.engine.set_split_drag_blur(next, true);
            self.blur_active_tab = Some(next);
        }
    }

    fn focused_tab_id(&self) -> u64 {
        if self.state.split_view.enabled
            && self.state.split_view.focused_pane == PaneFocus::Secondary
        {
            if let Some(sec) = self.state.split_view.secondary_tab_id {
                if self.state.tabs.iter().any(|t| t.id == sec) {
                    return sec;
                }
            }
        }
        self.state.active_tab_id
    }

    fn tab_index(&self, tab_id: u64) -> Option<usize> {
        self.state.tabs.iter().position(|t| t.id == tab_id)
    }

    fn build_internal_data(&self) -> InternalPageData {
        let focused_priv = self
            .tab_index(self.focused_tab_id())
            .is_some_and(|i| self.state.tabs[i].is_private);
        self.build_internal_data_for(focused_priv)
    }

    fn build_internal_data_for(&self, is_private: bool) -> InternalPageData {
        let p = theme::palette_with_style(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
            &self.state.custom_sidebar_hex,
            &self.state.custom_tab_hex,
            &self.state.custom_handle_hex,
            self.state.window_surface_style,
        );
        let accent_soft_hex = format!(
            "rgba({},{},{},{:.2})",
            p.accent.r(),
            p.accent.g(),
            p.accent.b(),
            if self.dark_mode() { 0.22 } else { 0.14 }
        );
        let zoom_pct = self
            .tab_index(self.focused_tab_id())
            .map(|i| (self.state.tabs[i].zoom * 100.0).round() as i32)
            .unwrap_or(100);
        let extensions = self
            .extensions
            .iter()
            .map(|e| {
                let is_ubol = e.id.to_ascii_lowercase().contains("ublock")
                    || e.manifest.name.to_ascii_lowercase().contains("ublock");
                ExtensionCardData {
                    id: e.id.clone(),
                    cws_id: e.cws_id().unwrap_or_default(),
                    name: e.manifest.name.clone(),
                    version: e.manifest.version.clone(),
                    mv_label: format!("MV{}", e.manifest.manifest_version),
                    description: e.manifest.description.clone(),
                    enabled: e.enabled,
                    pinned: self
                        .state
                        .pinned_extension_ids
                        .iter()
                        .any(|pid| pid.eq_ignore_ascii_case(&e.id)),
                    patterns: e.manifest.all_url_patterns().join(", "),
                    permissions: e.manifest.permissions.join(", "),
                    icon_data_uri: self
                        .ext_icon_data_uris
                        .get(&e.id)
                        .cloned()
                        .unwrap_or_default(),
                    folder_path: e.path.to_string_lossy().to_string(),
                    has_service_worker: e.has_service_worker(),
                    has_dashboard: is_ubol || e.options_rel_path().is_some(),
                    risk_level: e.audit_permissions().risk.id().to_string(),
                    risk_summary: e.audit_permissions().summary,
                }
            })
            .collect();
        let bookmarks = self
            .state
            .bookmarks
            .iter()
            .map(|b| (b.title.clone(), b.url.clone()))
            .collect();
        let history = self
            .state
            .history
            .iter()
            .take(250)
            .map(|h| (h.title.clone(), h.url.clone(), h.timestamp_secs))
            .collect();
        let downloads = self
            .state
            .downloads
            .iter()
            .take(120)
            .map(|d| {
                (
                    d.id,
                    d.filename.clone(),
                    d.url.clone(),
                    d.path.clone(),
                    d.status.label().to_string(),
                    d.timestamp_secs,
                    d.size_bytes,
                )
            })
            .collect();
        let mut download_progress = std::collections::HashMap::new();
        for d in &self.state.downloads {
            download_progress.insert(d.id, (d.received_bytes, d.total_bytes.max(d.size_bytes)));
        }
        let suspended_count = self.state.tabs.iter().filter(|t| t.suspended).count();

        let proc_stats = collect_runtime_process_stats();
        let ve_status = detect_vengine_status(
            &self.app_root,
            self.state.engine_backend,
            &self.webview2_version,
        );
        let news_items = self
            .news_items
            .iter()
            .take(48)
            .map(|n| {
                (
                    n.title.clone(),
                    n.url.clone(),
                    n.source.clone(),
                    n.category.clone(),
                    n.published.clone(),
                    n.image_url.clone(),
                )
            })
            .collect();
        let (newtab_wallpaper_css, newtab_wallpaper_id) = self.resolve_wallpaper_css_and_id();
        InternalPageData {
            dark_mode: self.dark_mode(),
            accent_name: self.state.accent.label().to_string(),
            frame_bg_hex: css_hex(p.frame_bg),
            canvas_hex: css_hex(p.canvas),
            surface_hex: css_hex(p.surface),
            border_hex: css_hex(p.border),
            ink_hex: css_hex(p.ink),
            muted_hex: css_hex(p.ink_muted),
            accent_hex: css_hex(p.accent),
            accent_soft_hex,
            webview2_version: self.webview2_version.clone(),
            search_engine_id: self.state.search_engine.id().to_string(),
            dns_provider_id: self.state.dns_provider.id().to_string(),
            dns_provider_label: self.state.dns_provider.label().to_string(),
            send_dnt: self.state.send_dnt,
            block_third_party_cookies: self.state.block_third_party_cookies,
            enable_drm: self.state.enable_drm,
            show_media_pill: self.state.show_media_pill,
            ublock_active: self.has_ublock_active(),
            private_tab_count: self.state.tabs.iter().filter(|t| t.is_private).count(),
            is_private,
            proxy_active: !self.state.proxy_url.trim().is_empty(),
            startup_mode_id: self.state.startup_mode.id().to_string(),
            show_newtab_pins: self.state.show_newtab_pins,
            show_newtab_recent: self.state.show_newtab_recent,
            download_dir: self.state.download_dir.clone(),
            shield_enabled: self.state.shield.enabled,
            blocked_total: self.state.total_blocked,
            custom_blocked_hosts: self.state.shield.custom_blocked_hosts.clone(),
            zoom_pct,
            idle_suspend_secs: self.state.idle_suspend_secs,
            tab_count: self.state.tabs.len(),
            suspended_count,
            bookmarks,
            extensions,
            history,
            downloads,
            download_progress,
            main_pid: proc_stats.main_pid,
            main_ram_mb: proc_stats.main_ram_mb,
            child_process_count: proc_stats.child_process_count,
            child_ram_mb: proc_stats.child_ram_mb,
            engine_backend_id: self.state.engine_backend.id().to_string(),
            engine_status_summary: ve_status.summary,
            cef_available: ve_status.cef_available,
            cef_runtime_dir: ve_status.cef_runtime_dir.to_string_lossy().to_string(),
            news_feed_mode_id: self.state.news_feed_mode.id().to_string(),
            news_items,
            newtab_wallpaper_css,
            newtab_wallpaper_id,
            adblock_auto_update: self.state.adblock_auto_update,
            adblock_can_install: self.adblock_status.download_url.is_some(),
            custom_accent_hex: self.state.custom_accent_hex.clone(),
            ask_download_location: self.state.ask_download_location,
            auto_pip_on_switch: self.state.auto_pip_on_switch,
            audio_boost_pct: self.state.audio_boost_pct,
            audio_spatial_mode_id: self.state.audio_spatial_mode.id().to_string(),
            quick_search_show_history: self.state.quick_search_show_history,
            quick_search_site_default: self.state.quick_search_site_default,
            adblock_update_status: self.adblock_status.message.clone(),
            adblock_update_url: self.adblock_status.release_url.clone(),
            adblock_update_available: self.adblock_status.update_available,
            news_region: self.state.news_region.clone(),
            news_category: self.state.news_category.clone(),
            wallpaper_photos: self
                .wallpaper_photos
                .iter()
                .map(|w| (w.id.clone(), w.title.clone(), w.url.clone()))
                .collect(),
            wallpaper_auto_switch: self.state.wallpaper_auto_switch.clone(),
            auto_recover_tabs: self.state.auto_recover_tabs,
            custom_sidebar_hex: self.state.custom_sidebar_hex.clone(),
            custom_tab_hex: self.state.custom_tab_hex.clone(),
            custom_handle_hex: self.state.custom_handle_hex.clone(),
            enable_privacy_report: self.state.enable_privacy_report,
            enable_vane_ai: self.state.enable_vane_ai,
            enable_vane_acoustics: self.state.enable_vane_acoustics,
            enable_tab_previews: self.state.enable_tab_previews,
            enable_universal_search: self.state.enable_universal_search,
            enable_smart_memory: self.state.enable_smart_memory,
            pdf_studio_enabled: self.state.pdf_studio_enabled,
            ext_progress_state: self.ext_progress_state.clone(),
            ext_progress_pct: self.ext_progress_pct,
            ext_progress_msg: self.ext_progress_msg.clone(),
            ext_developer_mode: self.state.ext_developer_mode,
            ext_pin_new_to_toolbar: self.state.ext_pin_new_to_toolbar,
            top_blocked_domains: {
                let mut counts: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
                for ev in &self.state.blocked_log {
                    let key = if !ev.host.trim().is_empty() {
                        ev.host.trim().to_ascii_lowercase()
                    } else if !ev.rule.trim().is_empty() {
                        ev.rule.trim().to_ascii_lowercase()
                    } else {
                        continue;
                    };
                    *counts.entry(key).or_insert(0) += 1;
                }
                let mut v: Vec<(String, u64)> = counts.into_iter().collect();
                v.sort_by(|a, b| b.1.cmp(&a.1));
                v.truncate(8);
                v
            },
            notes_json: serde_json::to_string(&self.notes_store).unwrap_or_default(),
            newtab_card_style: self.state.newtab_card_style.clone(),
            vengine_render_mode: self.state.vengine_render_mode.label().to_string(),
            native_tab_count: self.native_tab_count(),
            veil_search_engine_id: self.state.veil_search_engine.id().to_string(),
            veil_custom_search_url: self.state.veil_custom_search_url.clone(),
            veil_region_id: self.state.veil_region.id().to_string(),
            veil_proxy_url: self.state.veil_proxy_url.clone(),
            shield_default_mode: self.state.shield_default_mode,
            shield_ads_blocked: self
                .state
                .shield_site_stats
                .values()
                .map(|c| c[0] as u64)
                .sum(),
            shield_trackers_blocked: self
                .state
                .shield_site_stats
                .values()
                .map(|c| c[1] as u64)
                .sum(),
            shield_popups_blocked: self
                .state
                .shield_site_stats
                .values()
                .map(|c| c[2] as u64)
                .sum(),
            shield_custom_blocked: self
                .state
                .shield_site_stats
                .values()
                .map(|c| c[3] as u64)
                .sum(),
            shield_custom_rules: self.state.shield_custom_rules.clone(),
            shield_site_rows: {
                let mut hosts: BTreeSet<String> = BTreeSet::new();
                for k in self.state.shield_site_stats.keys() {
                    hosts.insert(k.clone());
                }
                for k in self.state.shield_site_modes.keys() {
                    hosts.insert(k.clone());
                }
                hosts
                    .into_iter()
                    .map(|h| {
                        let mode_opt = self.state.shield_site_modes.get(&h).copied();
                        let counts = self
                            .state
                            .shield_site_stats
                            .get(&h)
                            .copied()
                            .unwrap_or([0; 4]);
                        (h, mode_opt, counts)
                    })
                    .collect()
            },
            shield_cosmetic_rows: self
                .state
                .shield_cosmetic_rules
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            shield_recent_blocks: self
                .state
                .blocked_log
                .iter()
                .take(40)
                .map(|ev| {
                    let (cat, rest) = if let Some(r) = ev.rule.strip_prefix("[Ads] ") {
                        ("Ads", r)
                    } else if let Some(r) = ev.rule.strip_prefix("[Popup] ") {
                        ("Popup", r)
                    } else if let Some(r) = ev.rule.strip_prefix("[Custom] ") {
                        ("Custom", r)
                    } else if let Some(r) = ev.rule.strip_prefix("[Tracker] ") {
                        ("Tracker", r)
                    } else {
                        ("Tracker", ev.rule.as_str())
                    };
                    (ev.host.clone(), rest.to_string(), cat.to_string(), rest.to_string())
                })
                .collect(),
            cef_extensions_restart_needed: self.cef_extensions_restart_needed,
        }
    }

    fn refresh_open_internal_tabs(&mut self) {
        let mut visible_ids = vec![self.state.active_tab_id];
        if self.state.split_view.enabled {
            if let Some(sec) = self.state.split_view.secondary_tab_id {
                visible_ids.push(sec);
            }
        }
        let mut refresh_now: Vec<(u64, String, bool)> = Vec::new();
        for t in &self.state.tabs {
            if is_vane_url(&t.url) && self.engine.has_tab(t.id) {
                if visible_ids.contains(&t.id) {
                    refresh_now.push((t.id, t.url.clone(), t.is_private));
                    self.dirty_internal_tabs.remove(&t.id);
                } else {
                    self.dirty_internal_tabs.insert(t.id);
                }
            }
        }
        for (id, url, is_priv) in refresh_now {
            let data = self.build_internal_data_for(is_priv);
            self.engine.refresh_internal_page(id, &url, &data);
        }
    }

    fn sync_omnibox_to_focused(&mut self) {
        let id = self.focused_tab_id();
        if let Some(idx) = self.tab_index(id) {
            self.url_input = self.state.tabs[idx].url.clone();
        }
    }

    fn rescan_extensions(&mut self) {
        let (mut exts, errs) =
            scan_extensions_dir(&self.extensions_dir, &self.state.disabled_extensions);
        sort_extensions_ublock_first(&mut exts);
        self.extensions = exts;
        self.extension_errors = errs;
        self.ext_icon_data_uris = build_ext_icon_data_uris(&self.extensions);
        self.ext_icon_textures.clear();
        self.engine.sync_extensions(&self.extensions);
        self.extensions_dirty = true;
        self.refresh_open_internal_tabs();
        self.notice = Some((
            "Plugins rescanned. Reload active tab to apply changes.".to_string(),
            false,
        ));
    }

    fn toggle_extension_by_id(&mut self, id: &str) {
        let mut found = false;
        for ext in &mut self.extensions {
            if ext.id == id {
                ext.enabled = !ext.enabled;
                if ext.enabled {
                    self.state.disabled_extensions.remove(&ext.id);
                } else {
                    self.state.disabled_extensions.insert(ext.id.clone());
                }
                found = true;
                break;
            }
        }
        if found {
            self.engine.sync_extensions(&self.extensions);
            self.extensions_dirty = true;
            if self.cef_osr.is_some() {
                self.cef_extensions_restart_needed = true;
            }
            self.refresh_open_internal_tabs();
            self.persist();
        }
    }

    fn poll_favicons(&mut self, ctx: &egui::Context) {
        for img in self.favicon_loader.poll() {
            let color_image = egui::ColorImage::from_rgba_unmultiplied(
                [img.width as usize, img.height as usize],
                &img.rgba,
            );
            let tex = ctx.load_texture(
                format!("fav_{}", img.host),
                color_image,
                egui::TextureOptions::LINEAR,
            );
            self.favicon_textures.insert(img.host, tex);
        }
    }

    fn active_media_tab(&self) -> Option<(u64, MediaInfo)> {
        if let Some((&tid, info)) = self.tab_media.iter().find(|(tid, info)| {
            info.playing && self.state.tabs.iter().any(|t| t.id == **tid)
        }) {
            return Some((tid, info.clone()));
        }
        if let Some(tid) = self.last_media_tab {
            if self.state.tabs.iter().any(|t| t.id == tid) {
                if let Some(info) = self.tab_media.get(&tid) {
                    if info.active {
                        return Some((tid, info.clone()));
                    }
                }
            }
        }
        None
    }

    fn open_new_tab(&mut self, raw_url: &str, focus: bool) -> u64 {
        self.open_new_tab_with_privacy(raw_url, focus, false)
    }

    fn open_new_tab_with_privacy(&mut self, raw_url: &str, focus: bool, is_private: bool) -> u64 {
        let url = normalize_input_url_with_engine(raw_url, self.state.search_engine);
        if url == "vane://newtab"
            && !is_private
            && self.state.wallpaper_auto_switch == "every_tab"
            && !self.wallpaper_photos.is_empty()
        {
            self.wallpaper_cycle_idx =
                (self.wallpaper_cycle_idx + 1) % self.wallpaper_photos.len();
            self.state.newtab_wallpaper =
                self.wallpaper_photos[self.wallpaper_cycle_idx].url.clone();
        }
        let id = self.state.next_tab_id;
        self.state.next_tab_id += 1;
        let tab = if is_private {
            Tab::new_private(id, url)
        } else {
            Tab::new(id, url)
        };
        self.state.tabs.push(tab);
        self.auto_group_tab_by_rules(id);
        if focus {
            let prev_id = self.focused_tab_id();
            self.maybe_trigger_auto_pip(prev_id, id);
            // Opening a new tab ALWAYS shows that new tab full-width, keeping any existing split pair intact!
            self.state.split_view.enabled = false;
            self.state.split_view.secondary_tab_id = None;
            self.state.split_view.focused_pane = PaneFocus::Primary;
            self.state.active_tab_id = id;
            self.sync_omnibox_to_focused();
        }
        if !is_private {
            self.persist();
        }
        id
    }

    fn duplicate_tab(&mut self, tab_id: u64, frame: &eframe::Frame) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let url = self.state.tabs[idx].url.clone();
        let is_priv = self.state.tabs[idx].is_private;
        let new_id = self.open_new_tab_with_privacy(&url, true, is_priv);
        self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
    }

    fn close_other_tabs(&mut self, keep_id: u64) {
        let to_close: Vec<u64> = self
            .state
            .tabs
            .iter()
            .filter(|t| t.id != keep_id)
            .map(|t| t.id)
            .collect();
        for tid in to_close {
            self.engine.close_tab(tid);
            self.tab_media.remove(&tid);
            if self.last_media_tab == Some(tid) {
                self.last_media_tab = None;
            }
        }
        self.state.tabs.retain(|t| t.id == keep_id);
        if let Some(t) = self.state.tabs.first_mut() {
            t.split_partner = None;
        }
        self.state.active_tab_id = keep_id;
        self.state.split_view.enabled = false;
        self.state.split_view.secondary_tab_id = None;
        self.state.split_view.focused_pane = PaneFocus::Primary;
        self.sync_omnibox_to_focused();
        self.persist();
    }

    fn unlink_split_pair(&mut self, tab_id: u64) {
        let partner_opt = self.tab_index(tab_id).and_then(|i| self.state.tabs[i].split_partner);
        for t in &mut self.state.tabs {
            if t.id == tab_id || partner_opt == Some(t.id) {
                t.split_partner = None;
            }
        }
        if self.state.split_view.enabled
            && (self.state.active_tab_id == tab_id
                || self.state.split_view.secondary_tab_id == Some(tab_id)
                || partner_opt == Some(self.state.active_tab_id))
        {
            self.state.active_tab_id = tab_id;
            self.state.split_view.enabled = false;
            self.state.split_view.secondary_tab_id = None;
            self.state.split_view.focused_pane = PaneFocus::Primary;
        }
        self.sync_omnibox_to_focused();
        self.persist();
    }

    fn open_or_focus_internal_tab(&mut self, url: &str, frame: &eframe::Frame) {
        if let Some(existing) = self
            .state
            .tabs
            .iter()
            .find(|t| t.url.eq_ignore_ascii_case(url))
            .map(|t| t.id)
        {
            self.switch_to_tab(existing);
            self.ensure_tab_loaded(existing, frame, self.last_pane_rect);
        } else {
            let new_id = self.open_new_tab(url, true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }
    }

    fn switch_to_tab(&mut self, id: u64) {
        let prev_id = self.focused_tab_id();
        self.maybe_trigger_auto_pip(prev_id, id);
        if prev_id != id {
            let exit = self.tab_media.get(&id).is_some_and(|m| m.in_pip)
                || self.pip_tab_id == Some(id);
            if exit {
                self.media_exit_pip(id);
            }
        }
        let partner = self
            .tab_index(id)
            .and_then(|i| self.state.tabs[i].split_partner)
            .filter(|pid| *pid != id && self.tab_index(*pid).is_some());

        if let Some(pid) = partner {
            if self.state.split_view.enabled
                && ((self.state.active_tab_id == id
                    && self.state.split_view.secondary_tab_id == Some(pid))
                    || (self.state.active_tab_id == pid
                        && self.state.split_view.secondary_tab_id == Some(id)))
            {
                self.state.split_view.focused_pane = if self.state.active_tab_id == id {
                    PaneFocus::Primary
                } else {
                    PaneFocus::Secondary
                };
            } else {
                self.state.active_tab_id = id;
                self.state.split_view.secondary_tab_id = Some(pid);
                self.state.split_view.enabled = true;
                self.state.split_view.focused_pane = PaneFocus::Primary;
            }
            if let Some(t) = self.state.tabs.iter_mut().find(|t| t.id == pid) {
                t.touch();
            }
        } else {
            self.state.split_view.enabled = false;
            self.state.split_view.secondary_tab_id = None;
            self.state.split_view.focused_pane = PaneFocus::Primary;
            self.state.active_tab_id = id;
        }
        if let Some(t) = self.state.tabs.iter_mut().find(|t| t.id == id) {
            t.touch();
        }
        self.tab_last_used.insert(id, Instant::now());
        if let Some(pid) = partner {
            self.tab_last_used.insert(pid, Instant::now());
        }
        for tid in [id, self.state.active_tab_id] {
            if self.dirty_internal_tabs.remove(&tid) {
                if let Some(i) = self.tab_index(tid) {
                    let u = self.state.tabs[i].url.clone();
                    let priv_t = self.state.tabs[i].is_private;
                    if is_vane_url(&u) && self.engine.has_tab(tid) {
                        let data = self.build_internal_data_for(priv_t);
                        self.engine.refresh_internal_page(tid, &u, &data);
                    }
                }
            }
        }
        self.sync_omnibox_to_focused();
    }

    fn close_tab(&mut self, tab_id: u64) {
        if self.pip_tab_id == Some(tab_id) {
            self.media_exit_pip(tab_id);
            self.pip_tab_id = None;
        }
        self.engine.close_tab(tab_id);
        if let Some(ref mut cef) = self.cef_osr {
            cef.close_tab(tab_id);
        }
        self.cef_textures.remove(&tab_id);
        self.cef_cursors.remove(&tab_id);
        self.cef_console_logs.remove(&tab_id);
        self.cef_input_states.remove(&tab_id);
        if self.cef_focused_tab == Some(tab_id) {
            self.cef_focused_tab = None;
        }
        self.tab_media.remove(&tab_id);
        self.tab_loading_since.remove(&tab_id);
        self.tab_load_retried.remove(&tab_id);
        if self.last_media_tab == Some(tab_id) {
            self.last_media_tab = None;
        }
        if self.state.tabs.len() <= 1 {
            if let Some(tab) = self.state.tabs.first_mut() {
                tab.url = "vane://newtab".to_string();
                tab.title = "New Tab".to_string();
                tab.history_stack = vec!["vane://newtab".to_string()];
                tab.history_index = 0;
                tab.is_private = false;
                tab.split_partner = None;
                tab.loading = false;
                tab.error = None;
                tab.touch();
            }
            self.state.split_view.enabled = false;
            self.state.split_view.secondary_tab_id = None;
            self.state.split_view.focused_pane = PaneFocus::Primary;
            self.sync_omnibox_to_focused();
            self.persist();
            return;
        }
        let partner = self.tab_index(tab_id).and_then(|i| self.state.tabs[i].split_partner);
        for t in &mut self.state.tabs {
            if t.split_partner == Some(tab_id) {
                t.split_partner = None;
            }
        }
        if let Some(pos) = self.tab_index(tab_id) {
            let removed = self.state.tabs.remove(pos);
            if !removed.is_private && !removed.url.is_empty() && !is_vane_url(&removed.url) {
                self.recently_closed_urls.push(removed.url);
                if self.recently_closed_urls.len() > 20 {
                    self.recently_closed_urls.remove(0);
                }
            }
            let fallback_id = partner
                .filter(|pid| self.tab_index(*pid).is_some())
                .unwrap_or_else(|| self.state.tabs[pos.min(self.state.tabs.len() - 1)].id);
            if self.state.active_tab_id == tab_id {
                self.state.active_tab_id = fallback_id;
            }
            if self.state.split_view.secondary_tab_id == Some(tab_id)
                || self.state.split_view.secondary_tab_id == Some(self.state.active_tab_id)
                || partner.is_some()
            {
                self.state.split_view.secondary_tab_id = None;
                self.state.split_view.enabled = false;
                self.state.split_view.focused_pane = PaneFocus::Primary;
            }
            self.sync_omnibox_to_focused();
            self.persist();
        }
    }

    fn activate_split_with(&mut self, left_id: u64, right_id: u64) {
        if left_id == right_id {
            return;
        }
        if self.tab_index(left_id).is_none() || self.tab_index(right_id).is_none() {
            return;
        }
        // Unlink any old partners of left_id or right_id cleanly
        for t in &mut self.state.tabs {
            if t.split_partner == Some(left_id) || t.split_partner == Some(right_id) {
                t.split_partner = None;
            }
        }
        if let Some(i) = self.tab_index(left_id) {
            self.state.tabs[i].split_partner = Some(right_id);
            self.state.tabs[i].touch();
        }
        if let Some(i) = self.tab_index(right_id) {
            self.state.tabs[i].split_partner = Some(left_id);
            self.state.tabs[i].touch();
        }
        self.state.active_tab_id = left_id;
        self.state.split_view.secondary_tab_id = Some(right_id);
        self.state.split_view.enabled = true;
        self.state.split_view.focused_pane = PaneFocus::Secondary;
        self.sync_omnibox_to_focused();
        self.persist();
    }

    fn swap_split_panes(&mut self) {
        if !self.state.split_view.enabled {
            return;
        }
        if let Some(sec) = self.state.split_view.secondary_tab_id {
            let prev_primary = self.state.active_tab_id;
            self.state.active_tab_id = sec;
            self.state.split_view.secondary_tab_id = Some(prev_primary);
            self.state.split_view.focused_pane = match self.state.split_view.focused_pane {
                PaneFocus::Primary => PaneFocus::Secondary,
                PaneFocus::Secondary => PaneFocus::Primary,
            };
            self.sync_omnibox_to_focused();
            self.persist();
        }
    }

    fn toggle_split_view(&mut self) {
        if self.state.split_view.enabled {
            self.unlink_split_pair(self.focused_tab_id());
        } else {
            let primary = self.state.active_tab_id;
            let existing = self
                .tab_index(primary)
                .and_then(|i| self.state.tabs[i].split_partner)
                .filter(|id| *id != primary && self.tab_index(*id).is_some());
            let sec_id = existing
                .or_else(|| {
                    self.state
                        .tabs
                        .iter()
                        .find(|t| t.id != primary && t.split_partner.is_none())
                        .map(|t| t.id)
                })
                .unwrap_or_else(|| self.open_new_tab("vane://newtab", false));
            self.activate_split_with(primary, sec_id);
        }
    }

    fn pin_url(&mut self, title: String, url: String) {
        if url.trim().is_empty() || url.eq_ignore_ascii_case("vane://newtab") {
            return;
        }
        if !self.state.bookmarks.iter().any(|b| b.url == url) {
            self.state.bookmarks.push(Bookmark { title, url });
            self.refresh_open_internal_tabs();
            self.persist();
        }
    }

    fn ensure_tab_loaded(&mut self, tab_id: u64, frame: &eframe::Frame, rect: ContentRect) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let check_url = self.state.tabs[idx].url.clone();
        if self.should_render_cef_osr(tab_id, &check_url) {
            if self.state.tabs[idx].suspended {
                self.state.tabs[idx].touch();
            }
            return;
        }
        if self.state.tabs[idx].suspended {
            self.state.tabs[idx].touch();
        }
        if self.engine.needs_fresh_reload(tab_id) {
            self.reload_tab_fresh(tab_id, frame);
            return;
        }
        if self.engine.has_tab(tab_id) || self.state.tabs[idx].error.is_some() {
            return;
        }
        let url = self.state.tabs[idx].url.clone();
        let zoom = self.state.tabs[idx].zoom;
        let is_private = self.state.tabs[idx].is_private;
        let data = self.build_internal_data();
        let shield = self.effective_shield_config();
        if let Err(err) = self.engine.open_tab(
            tab_id,
            &url,
            frame,
            rect,
            &self.extensions,
            &shield,
            &data,
            zoom,
            is_private,
        ) {
            self.state.tabs[idx].error = Some(err);
        }
    }

    fn navigate_tab(&mut self, tab_id: u64, raw_input: &str, frame: &eframe::Frame) {
        let is_priv_hint = self
            .tab_index(tab_id)
            .is_some_and(|i| self.state.tabs[i].is_private);
        let url = if is_priv_hint {
            normalize_input_url_for_veil(
                raw_input,
                self.state.veil_search_engine,
                self.state.veil_region,
                &self.state.veil_custom_search_url,
            )
        } else {
            normalize_input_url_with_engine(raw_input, self.state.search_engine)
        };
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let (zoom, is_private, is_web) = {
            let tab = &mut self.state.tabs[idx];
            tab.push_url(url.clone());
            tab.error = None;
            let web = !is_vane_url(&url) && !url.starts_with("chrome-extension://");
            tab.loading = web;
            tab.touch();
            (tab.zoom, tab.is_private, web)
        };
        self.tab_load_retried.remove(&tab_id);
        if is_web {
            self.tab_loading_since.insert(tab_id, Instant::now());
        } else {
            self.tab_loading_since.remove(&tab_id);
        }
        if tab_id == self.focused_tab_id() {
            self.url_input = url.clone();
        }
        if self.should_render_cef_osr(tab_id, &url) {
            if self.engine.has_tab(tab_id) {
                self.engine.close_tab(tab_id);
            }
            if let Some(ref mut cef) = self.cef_osr {
                if cef.has_tab(tab_id) {
                    cef.navigate(tab_id, &url);
                }
            }
            if !is_private {
                self.record_history(&url, None);
                self.persist();
            }
            return;
        }
        if let Some(ref mut cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.close_tab(tab_id);
                self.cef_textures.remove(&tab_id);
                self.cef_cursors.remove(&tab_id);
            }
        }
        let data = self.build_internal_data();
        let shield = self.effective_shield_config();
        if let Err(err) = self.engine.navigate(
            tab_id,
            &url,
            frame,
            self.last_pane_rect,
            &self.extensions,
            &shield,
            &data,
            zoom,
            is_private,
        ) {
            if let Some(t) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                t.error = Some(err);
                t.loading = false;
            }
        }
        if !is_private {
            self.record_history(&url, None);
            self.persist();
        }
    }

    fn reload_tab_fresh(&mut self, tab_id: u64, frame: &eframe::Frame) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let url = self.state.tabs[idx].url.clone();
        let zoom = self.state.tabs[idx].zoom;
        let is_private = self.state.tabs[idx].is_private;
        self.state.tabs[idx].error = None;
        self.state.tabs[idx].touch();
        if self.should_render_cef_osr(tab_id, &url) {
            if let Some(ref cef) = self.cef_osr {
                if cef.has_tab(tab_id) {
                    cef.reload(tab_id);
                    return;
                }
            }
        }
        let data = self.build_internal_data();
        let shield = self.effective_shield_config();
        if let Err(err) = self.engine.reload_tab_fresh(
            tab_id,
            &url,
            frame,
            self.last_pane_rect,
            &self.extensions,
            &shield,
            &data,
            zoom,
            is_private,
        ) {
            self.state.tabs[idx].error = Some(err);
        }
    }

    fn toggle_shield(&mut self, focused_id: u64, current_url: &str, frame: &eframe::Frame) {
        if let Some(i) = self.ublock_extension_index() {
            let id = self.extensions[i].id.clone();
            self.toggle_extension_by_id(&id);
            self.extensions_dirty = false;
            if !is_vane_url(current_url) {
                self.reload_tab_fresh(focused_id, frame);
            }
        } else {
            self.state.shield.enabled = !self.state.shield.enabled;
            self.sync_cef_shield_flags();
            self.persist();
            if !is_vane_url(current_url) {
                self.reload_tab_fresh(focused_id, frame);
            } else {
                self.refresh_open_internal_tabs();
            }
        }
    }

    fn go_back(&mut self, tab_id: u64, frame: &eframe::Frame) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let cur_url = self.state.tabs[idx].url.clone();
        let target_opt = self.state.tabs[idx].go_back_url();
        let Some(target) = target_opt else {
            return;
        };
        if tab_id == self.focused_tab_id() {
            self.url_input = target.clone();
        }
        let zoom = self.state.tabs[idx].zoom;
        let is_private = self.state.tabs[idx].is_private;
        if is_vane_url(&cur_url) || is_vane_url(&target) {
            if !is_vane_url(&target) && self.should_render_cef_osr(tab_id, &target) {
                if self.engine.has_tab(tab_id) {
                    self.engine.close_tab(tab_id);
                }
                if let Some(ref mut cef) = self.cef_osr {
                    if cef.has_tab(tab_id) {
                        cef.navigate(tab_id, &target);
                    }
                }
            } else {
                if let Some(ref mut cef) = self.cef_osr {
                    if cef.has_tab(tab_id) {
                        cef.close_tab(tab_id);
                        self.cef_textures.remove(&tab_id);
                    }
                }
                let data = self.build_internal_data();
                let shield = self.effective_shield_config();
                let _ = self.engine.navigate(
                    tab_id,
                    &target,
                    frame,
                    self.last_pane_rect,
                    &self.extensions,
                    &shield,
                    &data,
                    zoom,
                    is_private,
                );
            }
        } else if self.cef_osr.as_ref().is_some_and(|c| c.has_tab(tab_id)) {
            if let Some(ref cef) = self.cef_osr {
                cef.go_back(tab_id);
            }
        } else {
            self.ensure_tab_loaded(tab_id, frame, self.last_pane_rect);
            self.engine.back(tab_id);
        }
        if !is_private {
            self.persist();
        }
    }

    fn go_forward(&mut self, tab_id: u64, frame: &eframe::Frame) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let cur_url = self.state.tabs[idx].url.clone();
        let target_opt = self.state.tabs[idx].go_forward_url();
        let Some(target) = target_opt else {
            return;
        };
        if tab_id == self.focused_tab_id() {
            self.url_input = target.clone();
        }
        let zoom = self.state.tabs[idx].zoom;
        let is_private = self.state.tabs[idx].is_private;
        if is_vane_url(&cur_url) || is_vane_url(&target) {
            if !is_vane_url(&target) && self.should_render_cef_osr(tab_id, &target) {
                if self.engine.has_tab(tab_id) {
                    self.engine.close_tab(tab_id);
                }
                if let Some(ref mut cef) = self.cef_osr {
                    if cef.has_tab(tab_id) {
                        cef.navigate(tab_id, &target);
                    }
                }
            } else {
                if let Some(ref mut cef) = self.cef_osr {
                    if cef.has_tab(tab_id) {
                        cef.close_tab(tab_id);
                        self.cef_textures.remove(&tab_id);
                    }
                }
                let data = self.build_internal_data();
                let shield = self.effective_shield_config();
                let _ = self.engine.navigate(
                    tab_id,
                    &target,
                    frame,
                    self.last_pane_rect,
                    &self.extensions,
                    &shield,
                    &data,
                    zoom,
                    is_private,
                );
            }
        } else if self.cef_osr.as_ref().is_some_and(|c| c.has_tab(tab_id)) {
            if let Some(ref cef) = self.cef_osr {
                cef.go_forward(tab_id);
            }
        } else {
            self.ensure_tab_loaded(tab_id, frame, self.last_pane_rect);
            self.engine.forward(tab_id);
        }
        if !is_private {
            self.persist();
        }
    }

    fn adjust_zoom(&mut self, tab_id: u64, delta: Option<f64>) {
        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        let next = match delta {
            Some(d) => ((self.state.tabs[idx].zoom + d) * 10.0).round() / 10.0,
            None => 1.0,
        }
        .clamp(0.5, 2.5);
        self.state.tabs[idx].zoom = next;
        self.engine.set_zoom(tab_id, next);
        if let Some(ref cef) = self.cef_osr {
            if cef.has_tab(tab_id) {
                cef.set_zoom_level(tab_id, next.ln() / 1.2_f64.ln());
            }
        }
        self.refresh_open_internal_tabs();
        self.persist();
    }

    fn record_history(&mut self, url: &str, title: Option<&str>) {
        if is_vane_url(url) || url == "about:blank" || url.starts_with("data:") {
            return;
        }
        let clean_title = title
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(|t| t.to_string())
            .unwrap_or_else(|| vane_core::short_title_for_url(url));
        if let Some(first) = self.state.history.first_mut() {
            if first.url == url {
                if !clean_title.is_empty() {
                    first.title = clean_title;
                }
                first.timestamp_secs = now_secs();
                return;
            }
        }
        self.state.history.insert(
            0,
            HistoryEntry {
                title: clean_title,
                url: url.to_string(),
                timestamp_secs: now_secs(),
            },
        );
        if self.state.history.len() > 500 {
            self.state.history.truncate(500);
        }
    }

    fn record_blocked(&mut self, tab_id: u64, rule: String) {
        self.state.total_blocked += 1;
        let mut host = "tracker".to_string();
        if let Some(tab) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
            tab.blocked_count += 1;
            host = extract_host(&tab.url).unwrap_or_else(|| "web".to_string());
        }
        self.state.blocked_log.insert(
            0,
            BlockedEvent {
                tab_id,
                host,
                rule,
                timestamp_secs: now_secs(),
            },
        );
        if self.state.blocked_log.len() > 50 {
            self.state.blocked_log.truncate(50);
        }
    }

    fn run_idle_suspension(&mut self, force: bool) -> usize {
        if !force && self.state.idle_suspend_secs == 0 {
            return 0;
        }
        let mut protected = BTreeSet::from([self.state.active_tab_id]);
        if self.state.split_view.enabled {
            if let Some(sec) = self.state.split_view.secondary_tab_id {
                protected.insert(sec);
            }
        }
        for (mid, info) in &self.tab_media {
            if info.playing || info.in_pip {
                protected.insert(*mid);
            }
        }
        let smart_grace = if !force && self.state.enable_smart_memory {
            self.state.idle_suspend_secs.max(300)
        } else {
            self.state.idle_suspend_secs
        };
        if !force && self.state.enable_smart_memory {
            for (tid, last) in &self.tab_last_used {
                if last.elapsed() < Duration::from_secs(smart_grace) {
                    protected.insert(*tid);
                }
            }
        }
        let threshold = if force { 0 } else { smart_grace };
        let ids = suspend_idle_tabs(&mut self.state.tabs, &protected, now_secs(), threshold);
        let count = ids.len();
        if !ids.is_empty() {
            for id in &ids {
                self.engine.unload_tab(*id);
                if let Some(ref mut cef) = self.cef_osr {
                    cef.close_tab(*id);
                }
                self.cef_textures.remove(id);
                self.cef_cursors.remove(id);
                self.cef_input_states.remove(id);
            }
            if force {
                self.set_notice(format!("Put {count} idle tab(s) to sleep."), false);
            }
            self.refresh_open_internal_tabs();
            self.persist();
        } else if force {
            self.set_notice("No eligible background tabs to sleep (active/split/media tabs stay awake).", false);
        }
        count
    }

    fn handle_page_command(
        &mut self,
        ctx: &egui::Context,
        tab_id: u64,
        cmd: &str,
        frame: &eframe::Frame,
    ) {
        if cmd == "theme:light" {
            self.set_theme(ctx, ThemeMode::Paper);
        } else if cmd == "theme:dark" {
            self.set_theme(ctx, ThemeMode::Ink);
        } else if let Some(accent_id) = cmd.strip_prefix("accent:") {
            if let Some(accent) = AccentTheme::from_id(accent_id) {
                self.set_accent(ctx, accent);
            }
        } else if let Some(engine_id) = cmd.strip_prefix("search_engine:") {
            if let Some(engine) = SearchEngine::from_id(engine_id) {
                self.state.search_engine = engine;
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(mode_id) = cmd.strip_prefix("startup:") {
            if let Some(mode) = StartupMode::from_id(mode_id) {
                self.state.startup_mode = mode;
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "newtab_pins_toggle" {
            self.state.show_newtab_pins = !self.state.show_newtab_pins;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "newtab_recent_toggle" {
            self.state.show_newtab_recent = !self.state.show_newtab_recent;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(mode_id) = cmd.strip_prefix("news_mode:") {
            if let Some(mode) = NewsFeedMode::from_id(mode_id) {
                self.state.news_feed_mode = mode;
                if mode != NewsFeedMode::Off && self.news_items.is_empty() {
                    self.news_fetcher.request_refresh();
                }
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "news_refresh" {
            self.news_fetcher
                .request_refresh_for(&self.state.news_region, &self.state.news_category);
            self.set_notice("Refreshing Media Insights...", false);
        } else if let Some(reg) = cmd.strip_prefix("news_region:") {
            self.state.news_region = reg.trim().to_ascii_lowercase();
            self.news_fetcher
                .request_refresh_for(&self.state.news_region, &self.state.news_category);
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(cat) = cmd.strip_prefix("news_category:") {
            self.state.news_category = cat.trim().to_ascii_lowercase();
            self.news_fetcher
                .request_refresh_for(&self.state.news_region, &self.state.news_category);
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(mode) = cmd.strip_prefix("newtab_card_style:") {
            let clean = match mode.trim().to_ascii_lowercase().as_str() {
                "translucent" => "translucent",
                "opaque" => "opaque",
                _ => "glass",
            };
            self.state.newtab_card_style = clean.to_string();
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(payload) = cmd.strip_prefix("add_cosmetic:") {
            if let Some((h, sel)) = payload.split_once('|') {
                let host = h.trim().to_ascii_lowercase();
                let selector = sel.trim().to_string();
                if !host.is_empty() && !selector.is_empty() {
                    let entry = self.state.shield_cosmetic_rules.entry(host.clone()).or_default();
                    if !entry.contains(&selector) {
                        entry.push(selector.clone());
                    }
                    let all_for_host = entry.clone();
                    self.engine.inject_cosmetic_rules(tab_id, &all_for_host);
                    self.persist();
                    self.set_notice(format!("Filter saved for {host}: {selector}"), false);
                }
            }
        } else if let Some(auto_mode) = cmd.strip_prefix("wallpaper_auto:") {
            self.state.wallpaper_auto_switch = auto_mode.trim().to_ascii_lowercase();
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "wallpaper_refresh" {
            self.news_fetcher.request_wallpapers();
            self.set_notice("Fetching fresh scenic wallpapers...", false);
        } else if let Some(cws_input) = cmd.strip_prefix("cws_install:") {
            match self.cws_installer.install(cws_input, None) {
                Ok(_) => self.set_notice("Downloading extension from Chrome Web Store...", false),
                Err(e) => self.set_notice(e, true),
            }
        } else if let Some(rest) = cmd.strip_prefix("custom_color_part:") {
            if let Some((part, hex)) = rest.split_once(':') {
                self.set_custom_part_color(ctx, part, hex);
            }
        } else if let Some(back_id) = cmd.strip_prefix("engine_backend:") {
            if let Some(backend) = VEngineBackend::from_id(back_id) {
                self.state.engine_backend = backend;
                let st = detect_vengine_status(&self.app_root, backend, &self.webview2_version);
                self.notice = Some((st.summary, false));
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "open_cef_dir" {
            let cef_dir = default_cef_runtime_dir(&self.app_root);
            let _ = std::fs::create_dir_all(&cef_dir);
            open_directory_in_explorer(&cef_dir);
        } else if cmd == "ask_dl_toggle" {
            self.state.ask_download_location = !self.state.ask_download_location;
            self.engine
                .set_ask_download_location(self.state.ask_download_location);
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "auto_pip_toggle" {
            self.state.auto_pip_on_switch = !self.state.auto_pip_on_switch;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(pct_str) = cmd.strip_prefix("audio_boost:") {
            if let Ok(pct) = pct_str.parse::<u16>() {
                self.state.audio_boost_pct = pct.clamp(100, 400);
                self.sync_sonic_all();
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(mode_id) = cmd.strip_prefix("audio_spatial:") {
            if let Some(mode) = AudioSpatialMode::from_id(mode_id) {
                self.state.audio_spatial_mode = mode;
                if let Some(preset) = mode.preset_eq_bands() {
                    self.state.audio_eq_bands = preset;
                }
                self.sync_sonic_all();
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "qs_history_toggle" {
            self.state.quick_search_show_history = !self.state.quick_search_show_history;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "qs_site_toggle" {
            self.state.quick_search_site_default = !self.state.quick_search_site_default;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "open_ubol_dashboard" {
            if let Some(dash_url) = self.engine.discover_ubol_dashboard_url() {
                let id = self.open_new_tab(&dash_url, true);
                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                self.set_notice("Opened uBlock Origin Lite dashboard.", false);
            } else {
                self.set_notice(
                    "uBlock Origin Lite dashboard opens once its MV3 worker is active. Visit any web page first, then retry.",
                    false,
                );
            }
        } else if let Some(feat) = cmd.strip_prefix("feature_toggle:") {
            match feat {
                "vane_ai" => {
                    self.state.enable_vane_ai = !self.state.enable_vane_ai;
                    if !self.state.enable_vane_ai {
                        self.ai_island_open = false;
                        self.ai_bar_open = false;
                        self.state.ai_panel_open = false;
                    }
                }
                "vane_acoustics" => {
                    self.state.enable_vane_acoustics = !self.state.enable_vane_acoustics;
                    if !self.state.enable_vane_acoustics {
                        self.acoustics_popover_open = false;
                        self.audio_panel_open = false;
                    }
                }
                "tab_previews" => {
                    self.state.enable_tab_previews = !self.state.enable_tab_previews;
                    if !self.state.enable_tab_previews {
                        self.hover_preview = None;
                    }
                }
                "privacy_report" => {
                    self.state.enable_privacy_report = !self.state.enable_privacy_report;
                }
                "universal_search" => {
                    self.state.enable_universal_search = !self.state.enable_universal_search;
                    if !self.state.enable_universal_search {
                        self.quick_search_open = false;
                    }
                }
                "smart_memory" => {
                    self.state.enable_smart_memory = !self.state.enable_smart_memory;
                }
                "pdf_studio" => {
                    self.state.pdf_studio_enabled = !self.state.pdf_studio_enabled;
                }
                _ => {}
            }
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "adblock_check_update" || cmd == "adblock_install_update" {
            let ver = self
                .ublock_extension_index()
                .map(|i| self.extensions[i].manifest.version.clone())
                .unwrap_or_else(|| "0.0.0".to_string());
            let auto_inst = cmd == "adblock_install_update" || self.state.adblock_auto_update;
            self.adblock_status.message =
                "Checking official uBlockOrigin/uBOL-home releases...".to_string();
            self.adblock_checker
                .check_with_auto(ver, auto_inst, self.extensions_dir.clone());
            self.push_ext_progress(
                "working",
                18,
                "Checking official uBlockOrigin/uBOL-home GitHub Releases...",
            );
            self.set_notice(
                "Checking official uBlockOrigin/uBOL-home GitHub Releases...",
                false,
            );
            self.refresh_open_internal_tabs();
        } else if cmd == "adblock_auto_toggle" {
            self.state.adblock_auto_update = !self.state.adblock_auto_update;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(wp) = cmd.strip_prefix("wallpaper:") {
            let clean = if wp == "none" {
                ""
            } else if let Some(u) = wp.strip_prefix("url:") {
                u
            } else {
                wp
            };
            self.state.newtab_wallpaper = clean.to_string();
            self.cached_wallpaper_data_uri = None;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "wallpaper_pick" {
            if let Some(path) = prompt_open_image_file_dialog() {
                let p_str = path.to_string_lossy().to_string();
                if let Some(uri) = encode_image_as_data_uri(&path) {
                    self.cached_wallpaper_data_uri = Some((p_str.clone(), uri));
                    self.state.newtab_wallpaper = p_str;
                    self.refresh_open_internal_tabs();
                    self.persist();
                } else {
                    self.notice = Some(("Wallpaper image must be PNG/JPG/WebP under 6 MB.".to_string(), true));
                }
            }
        } else if let Some(col) = cmd.strip_prefix("custom_color:") {
            if col == "reset" {
                self.state.custom_accent_hex.clear();
                theme::apply_with_custom(ctx, self.state.theme, self.state.accent, "");
                self.applied_theme = Some((self.state.theme, self.state.accent));
                self.window_frame_theme = None;
                self.refresh_open_internal_tabs();
                self.persist();
            } else {
                self.set_custom_color_hex(ctx, col);
            }
        } else if cmd == "toggle_ai_panel" {
            self.toggle_ai_panel();
        } else if cmd == "pdf_open_dialog" {
            if let Some(path) = prompt_open_pdf_dialog() {
                match read_pdf_base64(&path) {
                    Ok((name, b64)) => {
                        let name_js = serde_json::to_string(&name).unwrap_or_else(|_| "\"document.pdf\"".to_string());
                        let b64_js = serde_json::to_string(&b64).unwrap_or_else(|_| "\"\"".to_string());
                        self.engine.eval_js(
                            tab_id,
                            &format!("if(window.__vaneLoadPdf)window.__vaneLoadPdf({name_js}, {b64_js});"),
                        );
                        self.set_notice(format!("Opened {name} in Vane PDF Studio."), false);
                    }
                    Err(e) => self.set_notice(e, true),
                }
            }
        } else if cmd == "open_settings_vault" {
            self.settings_window_open = true;
            self.settings_section = SettingsSection::Vault;
        } else if let Some(u) = cmd.strip_prefix("open_url:") {
            if u.starts_with("https://") || u.starts_with("http://") {
                let id = self.open_new_tab(u, true);
                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
            }
        } else if let Some(secs_str) = cmd.strip_prefix("idle_secs:") {
            if let Ok(secs) = secs_str.parse::<u64>() {
                self.state.idle_suspend_secs = secs;
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "shield_toggle" {
            let cur_url = self
                .tab_index(tab_id)
                .map(|i| self.state.tabs[i].url.clone())
                .unwrap_or_else(|| "vane://settings".to_string());
            self.toggle_shield(tab_id, &cur_url, frame);
        } else if let Some(host) = cmd.strip_prefix("block_host:") {
            let h = host.trim().to_ascii_lowercase();
            if !h.is_empty() && !self.state.shield.custom_blocked_hosts.contains(&h) {
                self.state.shield.custom_blocked_hosts.push(h);
                self.persist();
                self.refresh_open_internal_tabs();
            }
        } else if let Some(host) = cmd.strip_prefix("unblock_host:") {
            let h = host.trim().to_ascii_lowercase();
            self.state.shield.custom_blocked_hosts.retain(|x| x != &h);
            self.persist();
            self.refresh_open_internal_tabs();
        } else if cmd == "clear_history" {
            self.state.history.clear();
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "clear_downloads" {
            self.state.downloads.clear();
            self.download_toast = None;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "dismiss_popups" {
            self.quick_search_open = false;
            self.context_menu = None;
            self.context_menu_opened_at = None;
            self.context_menu_was_focused = false;
            self.close_transient_overlays();
        } else if cmd == "toggle_pip" {
            self.toggle_pip_active();
        } else if let Some(target_url) = cmd.strip_prefix("open_new_tab:") {
            let trimmed = target_url.trim();
            if !trimmed.is_empty() {
                let id = self.open_new_tab(trimmed, true);
                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
            }
        } else if let Some(rest) = cmd.strip_prefix("delete_history:") {
            if let Some((ts_str, url)) = rest.split_once(':') {
                let ts = ts_str.parse::<u64>().unwrap_or(0);
                if let Some(pos) = self
                    .state
                    .history
                    .iter()
                    .position(|h| h.url == url && (ts == 0 || h.timestamp_secs == ts))
                {
                    self.state.history.remove(pos);
                    self.persist();
                }
            }
        } else if let Some(id_str) = cmd.strip_prefix("dl_open:") {
            if let Ok(id) = id_str.parse::<u64>() {
                if let Some(entry) = self.state.downloads.iter().find(|d| d.id == id) {
                    open_downloaded_file(&entry.path);
                }
            }
        } else if let Some(id_str) = cmd.strip_prefix("dl_reveal:") {
            if let Ok(id) = id_str.parse::<u64>() {
                if let Some(entry) = self.state.downloads.iter().find(|d| d.id == id) {
                    reveal_in_folder(&entry.path);
                }
            }
        } else if let Some(id_str) = cmd.strip_prefix("dl_remove:") {
            if let Ok(id) = id_str.parse::<u64>() {
                self.state.downloads.retain(|d| d.id != id);
                if self.download_toast.is_some_and(|(tid, _)| tid == id) {
                    self.download_toast = None;
                }
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "dl_open_folder" {
            let dir = effective_download_dir(&self.state.download_dir);
            open_directory_in_explorer(&dir);
        } else if cmd == "refresh_inspector" {
            let data = self.build_internal_data_for(false);
            self.engine
                .refresh_internal_page(tab_id, "vane://inspector", &data);
        } else if cmd == "clear_browsing_data" {
            match self.engine.clear_browsing_data() {
                Ok(()) => self.notice = Some(("Cleared vEngine cache and cookies.".to_string(), false)),
                Err(e) => self.notice = Some((e, true)),
            }
        } else if let Some(dns_id) = cmd.strip_prefix("dns:") {
            if let Some(provider) = DnsProvider::from_id(dns_id) {
                self.state.dns_provider = provider;
                self.refresh_open_internal_tabs();
                self.persist();
                self.notice = Some((
                    format!("Encrypted DNS set to {}. Restart Vane to apply.", provider.label()),
                    false,
                ));
            }
        } else if cmd == "dnt_toggle" {
            self.state.send_dnt = !self.state.send_dnt;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "cookies_toggle" {
            self.state.block_third_party_cookies = !self.state.block_third_party_cookies;
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some(("Cookie policy updated. Restart Vane to apply.".to_string(), false));
        } else if cmd == "drm_toggle" {
            self.state.enable_drm = !self.state.enable_drm;
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some(("DRM setting updated. Restart Vane to apply.".to_string(), false));
        } else if cmd == "media_pill_toggle" {
            self.state.show_media_pill = !self.state.show_media_pill;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "new_private_tab" {
            let id = self.open_new_tab_with_privacy("vane://newtab", true, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        } else if let Some(ext_id) = cmd.strip_prefix("ext_toggle:") {
            self.toggle_extension_by_id(ext_id);
        } else if let Some(ext_id) = cmd.strip_prefix("ext_remove:") {
            self.uninstall_extension_clean(ext_id);
        } else if let Some(folder_id) = cmd.strip_prefix("ext_update:") {
            let clean = folder_id.trim();
            let cws_id = read_cws_id_marker(&self.extensions_dir.join(clean)).or_else(|| {
                vane_engine::CWS_FEATURED_EXTENSIONS
                    .iter()
                    .find(|f| f.folder_name.eq_ignore_ascii_case(clean) || f.id.eq_ignore_ascii_case(clean))
                    .map(|f| f.id.to_string())
            });
            if let Some(id) = cws_id {
                match self.cws_installer.install(&id, None) {
                    Ok(_) => self.set_notice("Checking Chrome Web Store for update...", false),
                    Err(e) => self.set_notice(e, true),
                }
            } else {
                self.set_notice("This unpacked extension has no Chrome Web Store ID marker.", true);
            }
        } else if cmd == "ext_load_unpacked" {
            if let Some(src_dir) = prompt_pick_extension_folder() {
                let manifest_path = src_dir.join("manifest.json");
                if !manifest_path.exists() {
                    self.set_notice("Selected folder does not contain manifest.json.", true);
                } else {
                    let folder_name = src_dir
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unpacked-ext")
                        .to_string();
                    let dest = self.extensions_dir.join(&folder_name);
                    let _ = std::fs::create_dir_all(&self.extensions_dir);
                    fn copy_tree(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
                        std::fs::create_dir_all(dst)?;
                        for entry in std::fs::read_dir(src)? {
                            let entry = entry?;
                            let ty = entry.file_type()?;
                            let tgt = dst.join(entry.file_name());
                            if ty.is_dir() { copy_tree(&entry.path(), &tgt)?; } else { std::fs::copy(entry.path(), &tgt)?; }
                        }
                        Ok(())
                    }
                    let _ = std::fs::remove_dir_all(&dest);
                    match copy_tree(&src_dir, &dest) {
                        Ok(()) => {
                            vane_engine::sanitize_unpacked_extension(&dest);
                            self.rescan_extensions();
                            self.engine.invalidate_extension_contexts();
                            self.engine.sync_extensions(&self.extensions);
                            self.extensions_dirty = true;
                            if self.cef_osr.is_some() {
                                self.cef_extensions_restart_needed = true;
                                self.set_notice(format!("Loaded unpacked extension: {folder_name} (restart to load in vEngine)"), false);
                            } else {
                                self.set_notice(format!("Loaded unpacked extension: {folder_name}"), false);
                            }
                        }
                        Err(e) => self.set_notice(format!("Load unpacked failed: {e}"), true),
                    }
                }
            }
        } else if cmd == "ext_reload_tabs" {
            let web_ids: Vec<u64> = self
                .state
                .tabs
                .iter()
                .filter(|t| !is_vane_url(&t.url) && self.engine.has_tab(t.id))
                .map(|t| t.id)
                .collect();
            for wid in web_ids {
                self.reload_tab_fresh(wid, frame);
            }
            self.extensions_dirty = false;
            self.set_notice("Reloaded open tabs with latest extensions.", false);
        } else if cmd == "ext_check_updates" {
            let mut ids: Vec<String> = Vec::new();
            for ext in &self.extensions {
                let cws_id = read_cws_id_marker(&ext.path).or_else(|| {
                    vane_engine::CWS_FEATURED_EXTENSIONS
                        .iter()
                        .find(|f| {
                            f.folder_name.eq_ignore_ascii_case(&ext.id)
                                || f.id.eq_ignore_ascii_case(&ext.id)
                                || f.name.eq_ignore_ascii_case(&ext.manifest.name)
                        })
                        .map(|f| f.id.to_string())
                });
                if let Some(id) = cws_id {
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
            }
            if !ids.contains(&vane_engine::UBLOCK_LITE_CWS_ID.to_string()) {
                ids.push(vane_engine::UBLOCK_LITE_CWS_ID.to_string());
            }
            self.ext_check_total = ids.len();
            self.ext_check_done = 0;
            self.ext_check_ok = 0;
            self.ext_check_fail = 0;
            for id in &ids {
                let _ = self.cws_installer.install(id, None);
            }
            let msg = format!("Checking {} extension(s) on Chrome Web Store...", ids.len());
            self.push_ext_progress("working", 12, &msg);
            self.set_notice(msg, false);
        } else if let Some(txt) = cmd.strip_prefix("copy_text:") {
            let clean = txt.trim().to_string();
            if !clean.is_empty() {
                ctx.copy_text(clean);
                self.set_notice("Download link copied.", false);
            }
        } else if cmd == "ext_rescan" {
            self.rescan_extensions();
        } else if cmd == "ext_dev_mode_toggle" {
            self.state.ext_developer_mode = !self.state.ext_developer_mode;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if cmd == "ext_pin_new_toggle" {
            self.state.ext_pin_new_to_toolbar = !self.state.ext_pin_new_to_toolbar;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(pid) = cmd.strip_prefix("ext_pin:") {
            let pid = pid.trim();
            if !pid.is_empty() {
                if let Some(pos) = self
                    .state
                    .pinned_extension_ids
                    .iter()
                    .position(|x| x.eq_ignore_ascii_case(pid))
                {
                    self.state.pinned_extension_ids.remove(pos);
                } else {
                    self.state.pinned_extension_ids.push(pid.to_string());
                }
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if cmd == "shield_toggle_global" {
            self.state.shield.enabled = !self.state.shield.enabled;
            self.sync_vane_shield_engine();
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(m_str) = cmd.strip_prefix("shield_default_mode:") {
            if let Ok(m) = m_str.trim().parse::<u8>() {
                self.state.shield_default_mode = m.min(3);
                self.state.shield.enabled = m != 0;
                self.sync_vane_shield_engine();
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(rest) = cmd.strip_prefix("shield_site_mode:") {
            if let Some((host_raw, val)) = rest.rsplit_once(':') {
                let host = host_raw.trim().to_ascii_lowercase();
                if !host.is_empty() {
                    if val == "default" {
                        self.state.shield_site_modes.remove(&host);
                    } else if let Ok(m) = val.trim().parse::<u8>() {
                        self.state.shield_site_modes.insert(host.clone(), m.min(3));
                    }
                    self.sync_vane_shield_engine();
                    self.refresh_open_internal_tabs();
                    self.persist();
                }
            }
        } else if let Some(rule_raw) = cmd.strip_prefix("shield_add_rule:") {
            let rule = rule_raw.trim().to_string();
            if !rule.is_empty() && !self.state.shield_custom_rules.contains(&rule) {
                self.state.shield_custom_rules.push(rule);
                self.sync_vane_shield_engine();
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(idx_str) = cmd.strip_prefix("shield_del_rule:") {
            if let Ok(idx) = idx_str.trim().parse::<usize>() {
                if idx < self.state.shield_custom_rules.len() {
                    self.state.shield_custom_rules.remove(idx);
                    self.sync_vane_shield_engine();
                    self.refresh_open_internal_tabs();
                    self.persist();
                }
            }
        } else if let Some(host_raw) = cmd.strip_prefix("shield_allow_host:") {
            let host = host_raw.trim().to_ascii_lowercase();
            if !host.is_empty() {
                let rule = format!("@@{host}");
                if !self.state.shield_custom_rules.contains(&rule) {
                    self.state.shield_custom_rules.push(rule);
                }
                self.sync_vane_shield_engine();
                self.refresh_open_internal_tabs();
                self.persist();
                self.set_notice(format!("Allowlisted {host} in Vane Shield"), false);
            }
        } else if let Some(rest) = cmd.strip_prefix("shield_del_cosmetic:") {
            if let Some((host_raw, idx_str)) = rest.rsplit_once(':') {
                let host = host_raw.trim().to_ascii_lowercase();
                if let (Ok(idx), Some(list)) = (
                    idx_str.trim().parse::<usize>(),
                    self.state.shield_cosmetic_rules.get_mut(&host),
                ) {
                    if idx < list.len() {
                        list.remove(idx);
                        if list.is_empty() {
                            self.state.shield_cosmetic_rules.remove(&host);
                        }
                        self.sync_vane_shield_engine();
                        self.refresh_open_internal_tabs();
                        self.persist();
                    }
                }
            }
        } else if let Some(eid) = cmd.strip_prefix("veil_search:") {
            if let Some(eng) = VeilSearchEngine::from_id(eid) {
                self.state.veil_search_engine = eng;
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(tpl) = cmd.strip_prefix("veil_custom_search:") {
            self.state.veil_custom_search_url = tpl.trim().to_string();
            self.state.veil_search_engine = VeilSearchEngine::Custom;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if let Some(rid) = cmd.strip_prefix("veil_region:") {
            if let Some(reg) = VeilRegion::from_id(rid) {
                self.state.veil_region = reg;
                self.sync_veil_config();
                self.refresh_open_internal_tabs();
                self.persist();
            }
        } else if let Some(proxy_raw) = cmd.strip_prefix("veil_proxy:") {
            self.state.veil_proxy_url = proxy_raw.trim().to_string();
            self.sync_veil_config();
            self.refresh_open_internal_tabs();
            self.persist();
            self.set_notice(
                if self.state.veil_proxy_url.is_empty() {
                    "Veil proxy cleared (direct)".to_string()
                } else {
                    format!("Veil proxy updated: {}", self.state.veil_proxy_url)
                },
                false,
            );
        } else if cmd == "zoom:in" {
            self.adjust_zoom(tab_id, Some(0.1));
        } else if cmd == "zoom:out" {
            self.adjust_zoom(tab_id, Some(-0.1));
        } else if cmd == "zoom:reset" {
            self.adjust_zoom(tab_id, None);
        } else if cmd == "sleep_idle" {
            self.run_idle_suspension(true);
        } else if cmd == "devtools" {
            self.devtools_open = true;
            self.engine.request_devtools_snapshot(self.focused_tab_id());
        } else if cmd == "quick_search" {
            self.open_quick_search();
        } else if cmd == "focus_search" {
            if self.state.sidebar_open {
                self.focus_omnibox = true;
                self.select_omnibox_all = true;
            } else {
                self.top_bar_open = true;
                self.focus_top_bar = true;
                self.select_top_bar_all = true;
                self.top_bar_left_at = None;
                self.top_bar_opened_at = Some(Instant::now());
            }
        } else if cmd == "new_tab" {
            let new_id = self.open_new_tab("vane://newtab", true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        } else if cmd == "reopen_tab" {
            self.reopen_last_closed_tab(frame);
        } else if cmd == "close_tab" {
            let id = self.focused_tab_id();
            self.close_tab(id);
        } else if cmd == "next_tab" {
            self.cycle_tab(1, frame);
        } else if cmd == "prev_tab" {
            self.cycle_tab(-1, frame);
        } else if cmd == "toggle_bookmark" {
            self.toggle_bookmark_focused();
        } else if cmd == "go_back" {
            let id = self.focused_tab_id();
            self.go_back(id, frame);
        } else if cmd == "go_forward" {
            let id = self.focused_tab_id();
            self.go_forward(id, frame);
        } else if cmd == "toggle_max" {
            let is_max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            if let Some(fs_id) = self.fullscreen_tab.take() {
                if let Some(ref cef) = self.cef_osr {
                    if cef.has_tab(fs_id) {
                        cef.exit_fullscreen(fs_id);
                    }
                }
                self.engine.exit_fullscreen(fs_id);
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                if self.pre_fullscreen_maximized {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                }
                self.window_frame_theme = None;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
            }
        } else if let Some(num_str) = cmd.strip_prefix("tab_num:") {
            if let Ok(n) = num_str.parse::<usize>() {
                if n >= 1 && !self.state.tabs.is_empty() {
                    let target_idx = if n == 9 {
                        self.state.tabs.len() - 1
                    } else {
                        (n - 1).min(self.state.tabs.len() - 1)
                    };
                    let tid = self.state.tabs[target_idx].id;
                    self.switch_to_tab(tid);
                    self.ensure_tab_loaded(tid, frame, self.last_pane_rect);
                }
            }
        }
    }

    fn drain_events(&mut self, ctx: &egui::Context, frame: &eframe::Frame) {
        let events = self.engine.pump();
        for ev in events {
            match ev {
                EngineEvent::TitleChanged { tab_id, title } => {
                    let mut hist_update: Option<(String, String)> = None;
                    if let Some(tab) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        let trimmed = title.trim();
                        if !trimmed.is_empty() {
                            tab.title = trimmed.to_string();
                            if !tab.is_private
                                && !is_vane_url(&tab.url)
                                && !tab.url.starts_with("chrome-extension://")
                                && tab.url != "about:blank"
                            {
                                hist_update = Some((tab.url.clone(), trimmed.to_string()));
                            }
                        }
                        if is_vane_url(&tab.url)
                            || tab.url.starts_with("chrome-extension://")
                            || tab.url == "about:blank"
                        {
                            tab.loading = false;
                            self.tab_loading_since.remove(&tab_id);
                        }
                    }
                    if let Some((u, t)) = hist_update {
                        if let Some(h) = self.state.history.iter_mut().find(|h| h.url == u) {
                            h.title = t;
                        }
                    }
                }
                EngineEvent::UrlChanged { tab_id, url } => {
                    // Auto-close ad/popunder redirect tabs opened within the last 4 seconds
                    if self.state.block_ad_popups {
                        if let Some((opened_at, opener_id)) = self.popup_opened_at.get(&tab_id).copied() {
                            if opened_at.elapsed() <= Duration::from_secs(4) {
                                let opener_url = self
                                    .tab_index(opener_id)
                                    .map(|i| self.state.tabs[i].url.clone())
                                    .unwrap_or_default();
                                if let Some(rule) = vane_core::ShieldEngine::should_block_popup(
                                    &url,
                                    &opener_url,
                                    true,
                                    &self.state.shield.custom_blocked_hosts,
                                ) {
                                    self.popup_opened_at.remove(&tab_id);
                                    self.close_tab(tab_id);
                                    if self.tab_index(opener_id).is_some() {
                                        self.switch_to_tab(opener_id);
                                    }
                                    self.record_blocked(opener_id, rule.clone());
                                    self.set_notice(format!("Auto-closed ad popup tab ({rule})."), false);
                                    continue;
                                }
                            } else {
                                self.popup_opened_at.remove(&tab_id);
                            }
                        }
                    }
                    let focused = self.focused_tab_id() == tab_id;
                    if let Some(tab) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if tab.url != url {
                            tab.push_url(url.clone());
                        }
                        if is_vane_url(&url) || url.starts_with("chrome-extension://") {
                            tab.loading = false;
                            self.tab_loading_since.remove(&tab_id);
                        }
                    }
                    self.auto_group_tab_by_rules(tab_id);
                    if focused && !self.omnibox_focused && !self.top_bar_focused {
                        self.url_input = url;
                    }
                }
                EngineEvent::LoadStarted { tab_id } => {
                    self.tab_last_heartbeat.insert(tab_id, Instant::now());
                    if let Some(tab) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                        if !is_vane_url(&tab.url)
                            && !tab.url.starts_with("chrome-extension://")
                            && tab.url != "about:blank"
                        {
                            tab.loading = true;
                            self.tab_loading_since.insert(tab_id, Instant::now());
                        }
                    }
                }
                EngineEvent::LoadFinished { tab_id, url } => {
                    self.tab_loading_since.remove(&tab_id);
                    self.tab_load_retried.remove(&tab_id);
                    let host = host_short(&url).to_ascii_lowercase();
                    if let Some(rules) = self.state.shield_cosmetic_rules.get(&host) {
                        if !rules.is_empty() {
                            self.engine.inject_cosmetic_rules(tab_id, rules);
                        }
                    }
                    let (is_private, page_title) =
                        if let Some(tab) = self.state.tabs.iter_mut().find(|t| t.id == tab_id) {
                            tab.loading = false;
                            (tab.is_private, Some(tab.title.clone()))
                        } else {
                            (false, None)
                        };
                    if !is_private {
                        self.record_history(&url, page_title.as_deref());
                    }
                    self.sync_sonic_tab(tab_id);
                }
                EngineEvent::MediaStateChanged { tab_id, media } => {
                    if media.playing || media.active {
                        self.last_media_tab = Some(tab_id);
                        self.sync_sonic_tab(tab_id);
                    }
                    self.tab_media.insert(tab_id, media);
                }
                EngineEvent::FullScreenChanged { tab_id, active } => {
                    if active {
                        if self.fullscreen_tab.is_none() {
                            self.pre_fullscreen_maximized =
                                ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        }
                        self.fullscreen_tab = Some(tab_id);
                        self.top_bar_open = false;
                        self.top_bar_focused = false;
                        self.quick_search_open = false;
                        self.context_menu = None;
                        self.close_transient_overlays();
                        configure_fullscreen_window_frame(frame);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(true));
                    } else if self.fullscreen_tab == Some(tab_id) {
                        self.fullscreen_tab = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                        if self.pre_fullscreen_maximized {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                        }
                        self.window_frame_theme = None;
                    }
                    ctx.request_repaint();
                }
                EngineEvent::ContextMenuRequested { tab_id, info } => {
                    let root_origin = ctx
                        .input(|i| i.viewport().inner_rect)
                        .map(|r| r.min)
                        .unwrap_or(egui::pos2(120.0, 80.0));
                    let ppp = ctx.pixels_per_point().max(1.0);
                    let pane_x = self.last_pane_rect.x as f32 / ppp;
                    let pane_y = self.last_pane_rect.y as f32 / ppp;
                    let screen_pos = egui::pos2(
                        root_origin.x + pane_x + info.x,
                        root_origin.y + pane_y + info.y,
                    );
                    self.close_transient_overlays();
                    self.context_menu = Some((tab_id, info, screen_pos));
                    self.context_menu_opened_at = Some(Instant::now());
                    self.context_menu_was_focused = false;
                }
                EngineEvent::OpenNewTab { url, opener_tab_id, is_private } => {
                    let opener_url = self
                        .tab_index(opener_tab_id)
                        .map(|i| self.state.tabs[i].url.clone())
                        .unwrap_or_default();
                    if self.state.block_ad_popups {
                        if let Some(rule) = vane_core::ShieldEngine::should_block_popup(
                            &url,
                            &opener_url,
                            true,
                            &self.state.shield.custom_blocked_hosts,
                        ) {
                            self.record_blocked(opener_tab_id, rule.clone());
                            self.set_notice(format!("Blocked ad popup ({rule})."), false);
                            continue;
                        }
                    }
                    let new_id = self.open_new_tab_with_privacy(&url, true, is_private);
                    self.popup_opened_at.insert(new_id, (Instant::now(), opener_tab_id));
                    self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
                }
                EngineEvent::NavigateRequested { tab_id, input } => {
                    self.navigate_tab(tab_id, &input, frame);
                }
                EngineEvent::Command { tab_id, command } => {
                    self.handle_page_command(ctx, tab_id, &command, frame);
                }
                EngineEvent::DownloadStarted {
                    id: _,
                    url,
                    filename,
                    path,
                } => {
                    let focused_private = self
                        .tab_index(self.focused_tab_id())
                        .is_some_and(|i| self.state.tabs[i].is_private);
                    let entry_id = self.state.next_download_id;
                    self.state.next_download_id += 1;
                    self.state.downloads.insert(
                        0,
                        DownloadEntry {
                            id: entry_id,
                            filename: filename.clone(),
                            url,
                            path,
                            timestamp_secs: now_secs(),
                            status: DownloadStatus::InProgress,
                            size_bytes: 0,
                            received_bytes: 0,
                            total_bytes: 0,
                        },
                    );
                    if self.state.downloads.len() > 120 {
                        self.state.downloads.truncate(120);
                    }
                    self.download_toast = Some((entry_id, Instant::now()));
                    self.refresh_open_internal_tabs();
                    if !focused_private {
                        self.persist();
                    }
                }
                EngineEvent::DownloadCompleted { url, path, success } => {
                    let mut toast_id = None;
                    let found_idx = self
                        .state
                        .downloads
                        .iter()
                        .position(|d| {
                            d.status == DownloadStatus::InProgress
                                && path.as_deref().is_some_and(|p| !p.is_empty() && d.path == p)
                        })
                        .or_else(|| {
                            self.state
                                .downloads
                                .iter()
                                .position(|d| d.url == url && d.status == DownloadStatus::InProgress)
                        });
                    if let Some(idx) = found_idx {
                        let item = &mut self.state.downloads[idx];
                        item.status = if success {
                            DownloadStatus::Completed
                        } else {
                            DownloadStatus::Failed
                        };
                        if let Some(saved) = path {
                            let final_sz = std::fs::metadata(&saved)
                                .map(|m| m.len())
                                .unwrap_or(item.received_bytes.max(item.size_bytes));
                            item.size_bytes = final_sz;
                            item.received_bytes = final_sz;
                            item.total_bytes = final_sz;
                            item.path = saved;
                        }
                        toast_id = Some(item.id);
                    }
                    if let Some(id) = toast_id {
                        self.download_toast = Some((id, Instant::now()));
                    }
                    self.refresh_open_internal_tabs();
                    self.persist();
                }
                EngineEvent::TrackerBlocked { tab_id, rule } => {
                    let site_key = self
                        .tab_index(tab_id)
                        .and_then(|i| extract_host(&self.state.tabs[i].url))
                        .unwrap_or_else(|| "web".to_string())
                        .to_ascii_lowercase();
                    let lower_r = rule.to_ascii_lowercase();
                    let cat_idx = if lower_r.starts_with("youtube:")
                        || lower_r.contains("ad-")
                        || lower_r.contains("ads")
                        || lower_r.contains("doubleclick")
                    {
                        0usize
                    } else {
                        1usize
                    };
                    let entry = self
                        .state
                        .shield_site_stats
                        .entry(site_key)
                        .or_insert([0; 4]);
                    entry[cat_idx] = entry[cat_idx].saturating_add(1);
                    self.record_blocked(tab_id, rule);
                }
                EngineEvent::PopupBlocked { tab_id, rule } => {
                    let site_key = self
                        .tab_index(tab_id)
                        .and_then(|i| extract_host(&self.state.tabs[i].url))
                        .unwrap_or_else(|| "web".to_string())
                        .to_ascii_lowercase();
                    let entry = self
                        .state
                        .shield_site_stats
                        .entry(site_key)
                        .or_insert([0; 4]);
                    entry[2] = entry[2].saturating_add(1);
                    self.record_blocked(tab_id, rule.clone());
                    self.set_notice(format!("Blocked ad popup ({rule})."), false);
                }
                EngineEvent::TabHeartbeat { tab_id, js_heap_mb } => {
                    self.tab_last_heartbeat.insert(tab_id, Instant::now());
                    if js_heap_mb > 0.0 {
                        self.tab_js_heap_mb.insert(tab_id, js_heap_mb);
                    }
                }
                EngineEvent::NotesSaveRequested { json } => {
                    if let Ok(parsed) = serde_json::from_str::<NotesStore>(&json) {
                        self.notes_store = parsed;
                        if let Err(err) = save_notes_atomic(&self.notes_path, &self.notes_store) {
                            self.set_notice(err, true);
                        }
                    }
                }
                EngineEvent::AudioLevel { tab_id: _, level, bands } => {
                    self.audio_live_level = level.clamp(0.0, 1.0);
                    self.audio_live_bands = bands;
                }
                EngineEvent::DevToolsLog { tab_id: _, level, text } => {
                    if self.devtools_logs.len() >= 180 {
                        self.devtools_logs.remove(0);
                    }
                    self.devtools_logs.push((level, text));
                }
                EngineEvent::DevToolsNet { tab_id: _, method, url, status, ms } => {
                    if self.devtools_net.len() >= 120 {
                        self.devtools_net.remove(0);
                    }
                    self.devtools_net.push((method, url, status, ms));
                }
                EngineEvent::DevToolsSnapshot { tab_id: _, dom_tree, storage, source } => {
                    self.devtools_dom = dom_tree;
                    self.devtools_storage = storage;
                    self.devtools_source = source;
                }
                EngineEvent::CopyImagePng { b64 } => {
                    match copy_png_base64_to_clipboard(&b64) {
                        Ok(()) => self.set_notice("Image copied to clipboard.", false),
                        Err(e) => self.set_notice(e, true),
                    }
                }
                EngineEvent::SavePdfRequested { filename, b64 } => {
                    if let Some(dest) = prompt_save_pdf_dialog(&filename) {
                        match save_pdf_from_base64(&dest, &b64) {
                            Ok(n) => self.set_notice(format!("Saved PDF ({} KB).", (n / 1024).max(1)), false),
                            Err(e) => self.set_notice(e, true),
                        }
                    }
                }
                EngineEvent::NewtabSuggestRequested { tab_id, query } => {
                    let ans = evaluate_command(query.trim(), &self.fx_rates_usd).map(|a| {
                        serde_json::json!({
                            "result": a.result,
                            "subtitle": a.subtitle,
                            "copy": a.copy_value,
                        })
                    });
                    let mut list = Vec::new();
                    for s in self.collect_suggestions(&query, tab_id).into_iter().take(6) {
                        let kind_s = match s.kind {
                            SuggestionKind::OpenTab => "tab",
                            SuggestionKind::Bookmark => "bookmark",
                            SuggestionKind::History => "history",
                            SuggestionKind::SearchQuery | SuggestionKind::LiveSuggest => "search",
                        };
                        let (url, q_str) = match s.action {
                            SuggestionAction::Navigate(u) => (Some(u), None),
                            SuggestionAction::Search(q) => (None, Some(q)),
                            SuggestionAction::SwitchTab(_) => (None, None),
                        };
                        let host = s
                            .url
                            .as_deref()
                            .filter(|u| !is_vane_url(u))
                            .map(host_short)
                            .unwrap_or_default();
                        if url.is_some() || q_str.is_some() {
                            list.push(serde_json::json!({
                                "label": s.label,
                                "sub": s.sublabel,
                                "kind": kind_s,
                                "host": host,
                                "url": url,
                                "query": q_str,
                            }));
                        }
                    }
                    let payload = serde_json::json!({ "answer": ans, "items": list });
                    self.engine.eval_js(
                        tab_id,
                        &format!("if(window.__vaneShowNewtabSuggestions)window.__vaneShowNewtabSuggestions({payload});"),
                    );
                }
                EngineEvent::PageContextExtracted {
                    tab_id: _,
                    title,
                    url,
                    snippet,
                } => {
                    self.ai_island_ctx_title = title.clone();
                    self.ai_island_ctx_url = url.clone();
                    self.ai_island_ctx_snippet = snippet.clone();
                    if self.pending_gemini_prompt.is_some() {
                        let prompt = format!(
                            "Please analyze this active webpage tab:\nTitle: {title}\nURL: {url}\n\nContent excerpt:\n{snippet}"
                        );
                        self.pending_gemini_prompt = None;
                        self.state.ai_panel_open = true;
                        self.ai_panel_url = GEMINI_URL.to_string();
                        self.engine.inject_gemini_context(AI_SIDEBAR_TAB_ID, &prompt);
                        self.set_notice("Sent active tab context to Gemini.", false);
                    } else {
                        self.set_notice("Captured active tab context for Gemini.", false);
                    }
                }
                EngineEvent::Notice { message, is_error } => {
                    self.set_notice(message, is_error);
                }
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context, frame: &eframe::Frame, is_maximized: bool) {
        let mut toggle_sidebar = false;
        let mut open_tab = false;
        let mut open_private_tab = false;
        let mut reopen_tab = false;
        let mut open_quick_search = false;
        let mut close_id = None;
        let mut cycle_delta: isize = 0;
        let mut jump_tab_idx: Option<usize> = None;
        let mut nav_back = false;
        let mut nav_forward = false;
        let mut toggle_bm = false;
        let mut reload = false;
        let mut toggle_ext = false;
        let mut toggle_hist = false;
        let mut open_hist_tab = false;
        let mut toggle_dl = false;
        let mut toggle_settings = false;
        let mut toggle_split = false;
        let mut toggle_max = false;
        let mut zoom_delta: Option<Option<f64>> = None;
        let mut pinch_delta: f32 = 1.0;
        let mut open_devtools = false;
        let mut open_inspector = false;
        let mut toggle_pip = false;
        let mut escape = false;

        ctx.input(|i| {
            if i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::I) {
                open_inspector = true;
            }
            if i.modifiers.alt && !i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::P) {
                toggle_pip = true;
            }
            if i.modifiers.ctrl && !i.modifiers.shift && i.key_pressed(egui::Key::Space) {
                open_quick_search = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::S) {
                toggle_sidebar = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::K) {
                self.top_bar_open = true;
                self.focus_top_bar = true;
                self.select_top_bar_all = true;
                self.top_bar_left_at = None;
                self.top_bar_opened_at = Some(Instant::now());
            }
            if i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::N) {
                open_private_tab = true;
            }
            if i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::T) {
                reopen_tab = true;
            } else if i.modifiers.ctrl && i.key_pressed(egui::Key::T) {
                open_tab = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::W) {
                close_id = Some(self.focused_tab_id());
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Tab) {
                cycle_delta = if i.modifiers.shift { -1 } else { 1 };
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::D) {
                toggle_bm = true;
            }
            if i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft) {
                nav_back = true;
            }
            if i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight) {
                nav_forward = true;
            }
            // Mouse Extra1 / Extra2 hardware back/forward gesture buttons
            if i.pointer.button_pressed(egui::PointerButton::Extra1) {
                nav_back = true;
            }
            if i.pointer.button_pressed(egui::PointerButton::Extra2) {
                nav_forward = true;
            }
            // Trackpad pinch-to-zoom gesture
            let zd = i.zoom_delta();
            if (zd - 1.0).abs() > 0.02 {
                pinch_delta = zd;
            }
            if i.modifiers.ctrl {
                let keys = [
                    egui::Key::Num1,
                    egui::Key::Num2,
                    egui::Key::Num3,
                    egui::Key::Num4,
                    egui::Key::Num5,
                    egui::Key::Num6,
                    egui::Key::Num7,
                    egui::Key::Num8,
                    egui::Key::Num9,
                ];
                for (idx, k) in keys.iter().enumerate() {
                    if i.key_pressed(*k) {
                        jump_tab_idx = Some(idx);
                    }
                }
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::L) {
                if self.state.sidebar_open {
                    self.focus_omnibox = true;
                    self.select_omnibox_all = true;
                } else {
                    self.top_bar_open = true;
                    self.focus_top_bar = true;
                    self.select_top_bar_all = true;
                    self.top_bar_left_at = None;
                    self.top_bar_opened_at = Some(Instant::now());
                }
            }
            if (i.modifiers.ctrl && i.key_pressed(egui::Key::R)) || i.key_pressed(egui::Key::F5) {
                reload = true;
            }
            if i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::E) {
                toggle_ext = true;
            }
            if i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::H) {
                open_hist_tab = true;
            } else if i.modifiers.ctrl && i.key_pressed(egui::Key::H) {
                toggle_hist = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::J) {
                toggle_dl = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Comma) {
                toggle_settings = true;
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Backslash) {
                toggle_split = true;
            }
            if i.key_pressed(egui::Key::F11) {
                toggle_max = true;
            }
            if i.modifiers.ctrl
                && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus))
            {
                zoom_delta = Some(Some(0.1));
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Minus) {
                zoom_delta = Some(Some(-0.1));
            }
            if i.modifiers.ctrl && i.key_pressed(egui::Key::Num0) {
                zoom_delta = Some(None);
            }
            if self.state.enable_vane_ai
                && i.modifiers.ctrl
                && i.modifiers.shift
                && i.key_pressed(egui::Key::A)
            {
                self.ai_bar_open = !self.ai_bar_open;
                self.ai_island_open = self.ai_bar_open;
                self.ai_bar_left_at = None;
            }
            if i.key_pressed(egui::Key::F12)
                || (i.modifiers.ctrl && i.modifiers.shift && i.key_pressed(egui::Key::I))
            {
                open_devtools = true;
            }
            if i.key_pressed(egui::Key::Escape) {
                escape = true;
            }
        });

        let focused = self.focused_tab_id();
        if open_quick_search {
            self.open_quick_search();
        }
        if toggle_sidebar {
            self.state.sidebar_open = !self.state.sidebar_open;
            self.rail_tabs_hover = false;
            self.rail_tabs_left_at = None;
            self.close_transient_overlays();
            self.persist();
        }
        if reopen_tab {
            self.reopen_last_closed_tab(frame);
        }
        if open_tab {
            let new_id = self.open_new_tab("vane://newtab", true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }
        if open_private_tab {
            let new_id = self.open_new_tab_with_privacy("vane://newtab", true, true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }
        if let Some(id) = close_id {
            self.close_tab(id);
        }
        if cycle_delta != 0 {
            self.cycle_tab(cycle_delta, frame);
        }
        if let Some(n) = jump_tab_idx {
            if !self.state.tabs.is_empty() {
                let target_idx = if n == 8 {
                    self.state.tabs.len() - 1
                } else {
                    n.min(self.state.tabs.len() - 1)
                };
                let tid = self.state.tabs[target_idx].id;
                self.switch_to_tab(tid);
                self.ensure_tab_loaded(tid, frame, self.last_pane_rect);
            }
        }
        if toggle_bm {
            self.toggle_bookmark_focused();
        }
        if nav_back {
            self.go_back(focused, frame);
        }
        if nav_forward {
            self.go_forward(focused, frame);
        }
        if (pinch_delta - 1.0).abs() > 0.02 {
            let step = if pinch_delta > 1.0 { 0.05 } else { -0.05 };
            self.adjust_zoom(focused, Some(step));
        }
        if reload {
            if let Some(idx) = self.tab_index(focused) {
                let url = self.state.tabs[idx].url.clone();
                let data = self.build_internal_data();
                self.engine.reload(focused, &url, &data);
            }
        }
        if toggle_ext {
            self.toggle_plugins_popover();
        }
        if open_hist_tab {
            self.history_popover_open = false;
            self.open_or_focus_internal_tab("vane://history", frame);
        } else if toggle_hist {
            self.toggle_history_popover();
        }
        if toggle_dl {
            self.toggle_downloads_popover();
        }
        if toggle_settings {
            self.toggle_settings_window();
        }
        if toggle_split {
            self.toggle_split_view();
        }
        if toggle_max {
            if let Some(fs_id) = self.fullscreen_tab.take() {
                if let Some(ref cef) = self.cef_osr {
                    if cef.has_tab(fs_id) {
                        cef.exit_fullscreen(fs_id);
                    }
                }
                self.engine.exit_fullscreen(fs_id);
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                if self.pre_fullscreen_maximized {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                }
                self.window_frame_theme = None;
            } else {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
            }
        }
        if let Some(zd) = zoom_delta {
            self.adjust_zoom(focused, zd);
        }
        if open_devtools {
            self.devtools_open = true;
            self.engine.request_devtools_snapshot(focused);
        }
        if open_inspector {
            self.open_or_focus_internal_tab("vane://inspector", frame);
        }
        if toggle_pip {
            self.toggle_pip_active();
        }
        if escape {
            if let Some(fs_id) = self.fullscreen_tab.take() {
                self.engine.exit_fullscreen(fs_id);
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
                if self.pre_fullscreen_maximized {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                }
                self.window_frame_theme = None;
            }
            self.close_transient_overlays();
            self.quick_search_open = false;
            self.context_menu = None;
            self.settings_window_open = false;
            self.creating_folder = false;
            self.top_bar_open = false;
            self.top_bar_focused = false;
            self.top_bar_left_at = None;
            self.top_bar_opened_at = None;
            self.dragging_tab = None;
            self.set_drag_blur(None);
        }
    }

    fn toggle_bookmark_focused(&mut self) {
        let id = self.focused_tab_id();
        let Some(idx) = self.tab_index(id) else {
            return;
        };
        let url = self.state.tabs[idx].url.clone();
        let title = self.state.tabs[idx].title.clone();
        if let Some(pos) = self.state.bookmarks.iter().position(|b| b.url == url) {
            self.state.bookmarks.remove(pos);
        } else {
            self.state.bookmarks.push(Bookmark { title, url });
        }
        self.refresh_open_internal_tabs();
        self.persist();
    }

    fn create_folder(&mut self) {
        let trimmed = self.new_folder_name.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let id = self.state.next_folder_id;
        self.state.next_folder_id += 1;
        self.state.folders.push(BookmarkFolder {
            id,
            name: trimmed,
            collapsed: false,
            items: Vec::new(),
        });
        self.new_folder_name.clear();
        self.creating_folder = false;
        self.persist();
    }

    fn begin_drag(&mut self, frame: &eframe::Frame) {
        self.top_bar_open = false;
        self.top_bar_focused = false;
        self.top_bar_left_at = None;
        self.top_bar_opened_at = None;
        self.close_transient_overlays();
        start_native_window_drag(frame);
    }

    fn handle_window_resize_handles(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        is_maximized: bool,
    ) -> bool {
        if is_maximized
            || self.resizing_sidebar
            || self.resizing_split
            || self.dragging_tab.is_some()
        {
            return false;
        }
        let screen = ctx.screen_rect();
        let (hover_pos, primary_pressed) =
            ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
        let Some(pos) = hover_pos else {
            return false;
        };

        // Keep collapsed rail's controls (especially Min/Max/Close) unobstructed and easy to click
        if !self.state.sidebar_open
            && pos.x > screen.min.x + 3.0
            && pos.x < screen.min.x + 39.0
            && pos.y > screen.min.y + 3.0
            && pos.y < screen.max.y - 3.0
        {
            return false;
        }

        let edge = 4.0_f32;
        let on_left = pos.x <= screen.min.x + edge;
        let on_right = pos.x >= screen.max.x - edge;
        let on_top = pos.y <= screen.min.y + edge;
        let on_bottom = pos.y >= screen.max.y - edge;

        let dir = match (on_left, on_right, on_top, on_bottom) {
            (true, _, true, _) => Some((ResizeEdge::NorthWest, egui::CursorIcon::ResizeNwSe)),
            (_, true, true, _) => Some((ResizeEdge::NorthEast, egui::CursorIcon::ResizeNeSw)),
            (true, _, _, true) => Some((ResizeEdge::SouthWest, egui::CursorIcon::ResizeNeSw)),
            (_, true, _, true) => Some((ResizeEdge::SouthEast, egui::CursorIcon::ResizeNwSe)),
            (true, _, _, _) => Some((ResizeEdge::West, egui::CursorIcon::ResizeHorizontal)),
            (_, true, _, _) => Some((ResizeEdge::East, egui::CursorIcon::ResizeHorizontal)),
            (_, _, true, _) => Some((ResizeEdge::North, egui::CursorIcon::ResizeVertical)),
            (_, _, _, true) => Some((ResizeEdge::South, egui::CursorIcon::ResizeVertical)),
            _ => None,
        };

        if let Some((resize_edge, cursor)) = dir {
            ctx.set_cursor_icon(cursor);
            if primary_pressed {
                self.top_bar_open = false;
                self.top_bar_focused = false;
                self.top_bar_left_at = None;
                self.top_bar_opened_at = None;
                self.close_transient_overlays();
                start_native_window_resize(frame, resize_edge);
            }
            true
        } else {
            false
        }
    }
}

impl eframe::App for VaneApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        theme::palette_with_custom_parts(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
            &self.state.custom_sidebar_hex,
            &self.state.custom_tab_hex,
            &self.state.custom_handle_hex,
        )
        .frame_bg
        .to_normalized_gamma_f32()
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(ref mut cef) = self.cef_osr {
            cef.shutdown();
        }
        self.engine.shutdown();
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.poll_cef_events(ctx);
        let cur_pair = (self.state.theme, self.state.accent);
        if self.applied_theme != Some(cur_pair) {
            theme::apply_with_custom(ctx, self.state.theme, self.state.accent, &self.state.custom_accent_hex);
            self.applied_theme = Some(cur_pair);
        }
        if self.window_frame_theme != Some(cur_pair) {
            configure_native_window_frame(
                frame,
                self.dark_mode(),
                theme::border_rgb_with_custom(
                    self.state.theme,
                    self.state.accent,
                    &self.state.custom_accent_hex,
                ),
            );
            self.window_frame_theme = Some(cur_pair);
        }

        // Execute deferred context-menu actions cleanly AFTER child popup viewport closes
        // so Inspect Element / View Source never corrupt the root window bounds.
        if let Some(pending) = self.pending_ctx_action.take() {
            match pending {
                PendingContextAction::OpenDevTools(tid) => {
                    if let Some(ref cef) = self.cef_osr {
                        if cef.has_tab(tid) {
                            cef.open_devtools(tid);
                        } else {
                            self.devtools_open = true;
                            self.engine.request_devtools_snapshot(tid);
                        }
                    } else {
                        self.devtools_open = true;
                        self.engine.request_devtools_snapshot(tid);
                    }
                }
                PendingContextAction::OpenUrl { url, is_private } => {
                    let id = self.open_new_tab_with_privacy(&url, true, is_private);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                }
                PendingContextAction::SplitUrl {
                    tab_id,
                    url,
                    is_private,
                } => {
                    let id = self.open_new_tab_with_privacy(&url, false, is_private);
                    self.activate_split_with(tab_id, id);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                }
                PendingContextAction::OpenInAiPanel(url) => {
                    self.ai_panel_url = url.clone();
                    self.state.ai_panel_open = true;
                    if self.engine.has_tab(AI_SIDEBAR_TAB_ID) {
                        let data = self.build_internal_data_for(false);
                        let _ = self.engine.navigate(
                            AI_SIDEBAR_TAB_ID,
                            &url,
                            frame,
                            self.last_pane_rect,
                            &self.extensions,
                            &self.state.shield,
                            &data,
                            1.0,
                            false,
                        );
                    }
                    self.persist();
                }
            }
        }

        let screen = ctx.screen_rect();
        self.hover_preview = None;
        if let Some((pdf_tab_id, pdf_path, created_at)) = self.pending_open_pdf.clone() {
            if self.engine.has_tab(pdf_tab_id) && created_at.elapsed() >= Duration::from_millis(550) {
                self.pending_open_pdf = None;
                match read_pdf_base64(&pdf_path) {
                    Ok((name, b64)) => {
                        let name_js = serde_json::to_string(&name).unwrap_or_else(|_| "\"document.pdf\"".to_string());
                        let b64_js = serde_json::to_string(&b64).unwrap_or_else(|_| "\"\"".to_string());
                        self.engine.eval_js(
                            pdf_tab_id,
                            &format!("if(window.__vaneLoadPdf)window.__vaneLoadPdf({name_js}, {b64_js});"),
                        );
                        self.set_notice(format!("Opened {name} in Vane PDF Studio."), false);
                    }
                    Err(e) => self.set_notice(e, true),
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
        let cur_dark = self.dark_mode();
        if self.canvas_brush_dark != Some(cur_dark) {
            set_window_canvas_brush(frame, cur_dark);
            self.canvas_brush_dark = Some(cur_dark);
        }
        // Sanity guard: if a native DevTools popup ever shrinks root window below 520px wide, recover cleanly.
        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if !is_minimized && screen.width() > 0.0 && screen.width() < 520.0 {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(1120.0, 700.0)));
        }
        let cur_inner_rect = ctx.input(|i| i.viewport().inner_rect);
        if cur_inner_rect != self.last_root_inner_rect {
            let size_same = self.last_root_inner_rect.map(|r| r.size())
                == cur_inner_rect.map(|r| r.size());
            if size_same {
                self.engine.notify_position_changed();
            }
            self.last_root_inner_rect = cur_inner_rect;
        }
        let is_maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        let on_resize_edge = self.handle_window_resize_handles(ctx, frame, is_maximized);
        let (hover_pos, primary_pressed, secondary_pressed, any_down, double_clicked) =
            ctx.input(|i| {
                (
                    i.pointer.hover_pos(),
                    i.pointer.primary_pressed(),
                    i.pointer.secondary_pressed(),
                    i.pointer.any_down(),
                    i.pointer.button_double_clicked(egui::PointerButton::Primary),
                )
            });

        // Global outside-click dismissal on the main window
        if primary_pressed || secondary_pressed {
            if self.quick_search_open
                && self
                    .quick_search_opened_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(140))
            {
                self.quick_search_open = false;
            }
            if self.context_menu.is_some()
                && self
                    .context_menu_opened_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(160))
            {
                self.context_menu = None;
                self.context_menu_opened_at = None;
                self.context_menu_was_focused = false;
            }
            if self.tab_action_menu.is_some()
                && self
                    .tab_action_opened_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(160))
            {
                self.tab_action_menu = None;
                self.tab_action_opened_at = None;
                self.tab_action_was_focused = false;
            }
            if (self.rail_more_open
                || self.history_popover_open
                || self.downloads_popover_open
                || self.plugins_popover_open)
                && self
                    .popover_opened_at
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(160))
            {
                self.rail_more_open = false;
                self.history_popover_open = false;
                self.downloads_popover_open = false;
                self.plugins_popover_open = false;
                self.popover_opened_at = None;
                self.popover_was_focused = false;
            }
        }

        let sidebar_w = self.state.sidebar_width.clamp(220.0, 360.0);
        let sidebar_visible = self.state.sidebar_open;
        let current_rail_w = if sidebar_visible {
            sidebar_w + 6.0
        } else {
            40.0
        };
        if !any_down {
            self.grip_press_origin = None;
            self.grip_drag_triggered = false;
        }
        if primary_pressed {
            focus_native_window(frame);
        }
        self.poll_favicons(ctx);
        self.poll_and_request_suggestions(ctx);
        if let Some(items) = self.news_fetcher.poll() {
            if !items.is_empty() {
                self.news_items = items;
                self.refresh_open_internal_tabs();
            }
        }
        // Daily wallpaper auto-refresh check (fetches new Bing photos when date changes)
        let today_key = format!("{}", now_secs() / 86_400);
        if let Some(photos) = self.news_fetcher.poll_wallpapers() {
            if !photos.is_empty() {
                self.wallpaper_photos = photos;
                if self.state.wallpaper_auto_switch == "daily"
                    && (self.state.newtab_wallpaper.is_empty()
                        || self.state.wallpaper_last_date != today_key)
                {
                    let pick = (now_secs() / 86_400) as usize % self.wallpaper_photos.len();
                    self.state.newtab_wallpaper = self.wallpaper_photos[pick].url.clone();
                    self.state.wallpaper_last_date = today_key.clone();
                    self.persist();
                }
                self.refresh_open_internal_tabs();
            }
        }
        // Poll VaneSDK vRenderM Native backend responses (+ upload decoded PNG/JPEG GPU textures)
        for (ntab_id, doc) in self.vrenderm_fetcher.poll() {
            let final_url = doc.final_url.clone();
            let req_url = doc.requested_url.clone();
            let title = doc.title.clone();
            let is_err = doc.error.is_some();
            if self.native_img_textures.len() > 128 {
                self.native_img_textures.clear();
            }
            for (img_url, im) in &doc.images {
                if !self.native_img_textures.contains_key(img_url) && im.width > 0 && im.height > 0 {
                    let expected = (im.width as usize) * (im.height as usize) * 4;
                    if im.rgba.len() == expected {
                        let color_img = egui::ColorImage::from_rgba_unmultiplied(
                            [im.width as usize, im.height as usize],
                            &im.rgba,
                        );
                        let tex = ctx.load_texture(
                            format!("vrenderm_img:{img_url}"),
                            color_img,
                            egui::TextureOptions::LINEAR,
                        );
                        self.native_img_textures.insert(img_url.clone(), tex);
                    }
                }
            }
            if self
                .native_loading_url
                .get(&ntab_id)
                .is_some_and(|u| u == &req_url || u == &final_url)
            {
                self.native_loading_url.remove(&ntab_id);
            }
            self.native_docs.insert(ntab_id, doc);
            if let Some(idx) = self.tab_index(ntab_id) {
                if self.state.tabs[idx].url == req_url || self.state.tabs[idx].url == final_url {
                    self.state.tabs[idx].loading = false;
                    if !is_err && !final_url.is_empty() && final_url != self.state.tabs[idx].url {
                        self.state.tabs[idx].url = final_url.clone();
                    }
                    if !title.is_empty() {
                        self.state.tabs[idx].title = title.clone();
                    }
                    if !is_err && !self.state.tabs[idx].is_private {
                        self.record_history(&final_url, Some(&title));
                    }
                }
            }
            self.tab_last_heartbeat.insert(ntab_id, Instant::now());
            ctx.request_repaint();
        }
        // Periodic Auto-Refresh timer — wakes even when idle & never interrupts active media
        if self.state.auto_refresh_secs > 0 {
            let elapsed_secs = self.last_auto_refresh.elapsed().as_secs();
            if elapsed_secs >= self.state.auto_refresh_secs {
                self.last_auto_refresh = Instant::now();
                let active_id = self.focused_tab_id();
                let media_busy = self
                    .tab_media
                    .get(&active_id)
                    .is_some_and(|m| m.playing || m.active);
                let active_url = self
                    .tab_index(active_id)
                    .map(|i| self.state.tabs[i].url.clone())
                    .unwrap_or_default();
                if !media_busy && !is_vane_url(&active_url) && !active_url.is_empty() {
                    if self.should_render_native(active_id, &active_url) {
                        self.native_loading_url.insert(active_id, active_url.clone());
                        if let Some(idx) = self.tab_index(active_id) {
                            self.state.tabs[idx].loading = true;
                        }
                        self.vrenderm_fetcher.fetch(active_id, active_url);
                    } else if self.engine.has_tab(active_id) {
                        let data = self.build_internal_data();
                        self.engine.reload(active_id, &active_url, &data);
                    }
                    self.tab_last_heartbeat.insert(active_id, Instant::now());
                }
            } else {
                let rem = self.state.auto_refresh_secs.saturating_sub(elapsed_secs);
                ctx.request_repaint_after(Duration::from_secs(rem.clamp(1, 5)));
            }
        }
        // Auto-recover unresponsive/errored tabs watchdog
        if self.state.auto_recover_tabs {
            let mut check_ids = vec![self.focused_tab_id()];
            if self.state.split_view.enabled {
                if let Some(sec) = self.state.split_view.secondary_tab_id {
                    if !check_ids.contains(&sec) {
                        check_ids.push(sec);
                    }
                }
            }
            let has_web_tab = check_ids.iter().any(|tid| {
                self.tab_index(*tid)
                    .is_some_and(|i| !is_vane_url(&self.state.tabs[i].url) && !self.state.tabs[i].suspended)
            });
            if has_web_tab {
                if self.last_recovery_check.elapsed() >= Duration::from_secs(5) {
                    self.last_recovery_check = Instant::now();
                    for tid in check_ids {
                        let cooldown_ok = self
                            .tab_last_recovered
                            .get(&tid)
                            .is_none_or(|t| t.elapsed() >= Duration::from_secs(60));
                        if !cooldown_ok {
                            continue;
                        }
                        let Some((url, has_err, loading, suspended)) = self.tab_index(tid).map(|i| {
                            let t = &self.state.tabs[i];
                            (t.url.clone(), t.error.is_some(), t.loading, t.suspended)
                        }) else {
                            continue;
                        };
                        if suspended || is_vane_url(&url) || url.is_empty() {
                            continue;
                        }
                        let media_busy = self
                            .tab_media
                            .get(&tid)
                            .is_some_and(|m| m.playing || m.in_pip);
                        if media_busy {
                            continue;
                        }
                        let stalled_hb = !loading
                            && !self.should_render_native(tid, &url)
                            && self.engine.has_tab(tid)
                            && self
                                .tab_last_heartbeat
                                .get(&tid)
                                .is_some_and(|hb| hb.elapsed() >= Duration::from_secs(45));
                        if has_err || stalled_hb {
                            self.tab_last_recovered.insert(tid, Instant::now());
                            self.tab_last_heartbeat.insert(tid, Instant::now());
                            if let Some(idx) = self.tab_index(tid) {
                                self.state.tabs[idx].error = None;
                            }
                            self.reload_tab_fresh(tid, frame);
                            self.set_notice("Auto-recovered unresponsive tab.", false);
                        }
                    }
                }
                ctx.request_repaint_after(Duration::from_secs(5));
            }
        }
        if let Some(rates) = self.fx_fetcher.poll() {
            self.fx_rates_usd = rates;
        }
        for ev in self.cws_installer.poll() {
            if !ev.finished {
                self.push_ext_progress("working", ev.progress_pct as u32, &ev.message);
                continue;
            }
            if ev.pending_approval {
                self.push_ext_progress("working", 95, &ev.message);
                self.set_notice(format!("Review permissions for {} before installing.", ev.display_name), false);
                self.pending_ext_approval = Some(ev);
                self.settings_window_open = true;
                self.settings_section = SettingsSection::Extensions;
                continue;
            }
            if self.ext_check_total > 0 {
                self.ext_check_done += 1;
                if ev.success {
                    self.ext_check_ok += 1;
                } else {
                    self.ext_check_fail += 1;
                }
            }
            if ev.success {
                self.rescan_extensions();
                if self.state.ext_pin_new_to_toolbar {
                    if let Some(new_ext) = self.extensions.iter().find(|e| {
                        e.cws_id()
                            .is_some_and(|cid| cid.eq_ignore_ascii_case(&ev.extension_id))
                            || e.id.eq_ignore_ascii_case(&ev.extension_id)
                    }) {
                        let new_id = new_ext.id.clone();
                        if !self
                            .state
                            .pinned_extension_ids
                            .iter()
                            .any(|x| x.eq_ignore_ascii_case(&new_id))
                        {
                            self.state.pinned_extension_ids.push(new_id);
                            self.persist();
                        }
                    }
                }
                self.engine.invalidate_extension_contexts();
                self.engine.sync_extensions(&self.extensions);
                self.extensions_dirty = true;
                if self.cef_osr.is_some() {
                    self.cef_extensions_restart_needed = true;
                }
                if ev.extension_id == vane_engine::UBLOCK_LITE_CWS_ID {
                    self.adblock_status.update_available = false;
                    self.adblock_status.message = format!(
                        "Up to date via Chrome Web Store (v{})",
                        ev.version.unwrap_or_default()
                    );
                }
                self.set_notice(format!("{} — applying now.", ev.message), false);
                let visible_web_ids: Vec<u64> = self
                    .state
                    .tabs
                    .iter()
                    .filter(|t| {
                        !is_vane_url(&t.url)
                            && (t.id == self.state.active_tab_id
                                || (self.state.split_view.enabled
                                    && self.state.split_view.secondary_tab_id == Some(t.id)))
                    })
                    .map(|t| t.id)
                    .collect();
                for wid in visible_web_ids {
                    self.reload_tab_fresh(wid, frame);
                }
            } else {
                if ev.extension_id == vane_engine::UBLOCK_LITE_CWS_ID {
                    self.adblock_status.message = ev.message.clone();
                }
                self.set_notice(ev.message.clone(), true);
            }
            if self.ext_check_total == 0 {
                let st = if ev.success { "done" } else { "error" };
                self.push_ext_progress(st, 100, &ev.message);
            }
            self.refresh_open_internal_tabs();
            if self.ext_check_total > 0 {
                let pct = ((self.ext_check_done as f32 / self.ext_check_total as f32) * 100.0)
                    .round()
                    .clamp(12.0, 100.0) as u32;
                if self.ext_check_done >= self.ext_check_total {
                    let msg = if self.ext_check_fail == 0 {
                        format!(
                            "All {} extension(s) checked & up to date.",
                            self.ext_check_ok
                        )
                    } else {
                        format!(
                            "Checked {}: {} updated, {} failed.",
                            self.ext_check_total, self.ext_check_ok, self.ext_check_fail
                        )
                    };
                    let st = if self.ext_check_fail == 0 { "done" } else { "error" };
                    self.push_ext_progress(st, 100, &msg);
                    self.set_notice(msg, self.ext_check_fail > 0);
                    self.ext_check_total = 0;
                } else {
                    let msg = format!(
                        "Checking extensions ({}/{})...",
                        self.ext_check_done, self.ext_check_total
                    );
                    self.push_ext_progress("working", pct, &msg);
                }
            }
        }
        if let Some(st) = self.adblock_checker.poll() {
            let msg = st.message.clone();
            let installed_now = st.installed_now;
            let prog_state = if !st.checked_ok {
                "error"
            } else {
                "done"
            };
            self.adblock_status = st;
            self.state.adblock_last_checked_secs = now_secs();
            if installed_now {
                self.rescan_extensions();
                self.engine.invalidate_extension_contexts();
                self.engine.sync_extensions(&self.extensions);
                self.extensions_dirty = true;
            }
            self.push_ext_progress(prog_state, 100, &msg);
            self.set_notice(msg, prog_state == "error");
            self.refresh_open_internal_tabs();
        }
        // Keep open tabs & playing videos safely in memory — never force-reload active sessions.
        if self.ext_progress_state == "done"
            && self.ext_progress_done_at.is_some_and(|t| t.elapsed() >= Duration::from_millis(4500))
        {
            self.ext_progress_state.clear();
            self.ext_progress_pct = 0;
            self.ext_progress_msg.clear();
            self.ext_progress_done_at = None;
            self.refresh_open_internal_tabs();
        }
        // Live concurrent download byte tracking (.crdownload or final path)
        if self.state.downloads.iter().any(|d| d.status == DownloadStatus::InProgress) {
            let should_poll = self.last_dl_poll.is_none_or(|t| t.elapsed() >= Duration::from_millis(250));
            if should_poll {
                self.last_dl_poll = Some(Instant::now());
                let mut changed = false;
                for d in self.state.downloads.iter_mut() {
                    if d.status != DownloadStatus::InProgress || d.path.is_empty() {
                        continue;
                    }
                    let cr_path = format!("{}.crdownload", d.path);
                    let cur = std::fs::metadata(&cr_path)
                        .or_else(|_| std::fs::metadata(&d.path))
                        .map(|m| m.len())
                        .unwrap_or(d.received_bytes);
                    if cur != d.received_bytes {
                        d.received_bytes = cur;
                        changed = true;
                    }
                }
                if changed {
                    self.refresh_open_internal_tabs();
                }
                ctx.request_repaint_after(Duration::from_millis(260));
            }
        }
        // Poll real 60 FPS Windows WASAPI loopback + rustfft 32-band spectrum analyzer
        let viz_snap = self.audio_viz.snapshot();
        self.audio_viz_active = viz_snap.active;
        if viz_snap.active {
            self.audio_viz_bands = viz_snap.bands;
            self.audio_viz_peaks = viz_snap.peaks;
            if viz_snap.rms > self.audio_live_level {
                self.audio_live_level = viz_snap.rms.clamp(0.0, 1.0);
            }
        } else {
            for i in 0..32 {
                let s_idx = (i * 15 / 31).min(15);
                let target = self.audio_live_bands[s_idx];
                let cur = self.audio_viz_bands[i];
                self.audio_viz_bands[i] = if target >= cur {
                    cur + (target - cur) * 0.45
                } else {
                    (cur * 0.88).max(0.0)
                };
                self.audio_viz_peaks[i] = (self.audio_viz_peaks[i] - 0.015).max(self.audio_viz_bands[i]);
            }
        }
        // Smooth 28-band spectrum interpolation & decay for mini-player indicator.
        for i in 0..28 {
            let pos = (i as f32 / 27.0) * 15.0;
            let src_idx = (pos.floor() as usize).min(15);
            let next_idx = (src_idx + 1).min(15);
            let frac = pos - pos.floor();
            let target = self.audio_live_bands[src_idx] * (1.0 - frac)
                + self.audio_live_bands[next_idx] * frac;
            let cur = self.audio_smooth_bands[i];
            self.audio_smooth_bands[i] = if target >= cur {
                cur + (target - cur) * 0.48
            } else {
                (cur * 0.87).max(0.0)
            };
        }
        for b in &mut self.audio_live_bands {
            *b = (*b * 0.90).max(0.0);
        }
        self.audio_live_level = (self.audio_live_level * 0.92).max(0.0);
        if self.state.enable_tab_previews
            && self.last_thumb_capture_at.elapsed() >= Duration::from_secs(6)
            && is_vane_process_foreground()
            && !is_minimized
            && !self.top_bar_open
            && !self.quick_search_open
            && !self.settings_window_open
            && self.hover_preview.is_none()
            && self.tab_action_menu.is_none()
            && !self.acoustics_popover_open
            && self.context_menu.is_none()
        {
            self.last_thumb_capture_at = Instant::now();
            let aid = self.focused_tab_id();
            self.capture_tab_thumbnail(aid, ctx, frame);
        }

        if self.resizing_ai_panel {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            if let Some(pos) = hover_pos {
                let right_w = (screen.max.x - pos.x).round().clamp(320.0, 560.0);
                self.state.ai_panel_width = right_w;
            }
            ctx.request_repaint();
            if !any_down {
                self.resizing_ai_panel = false;
                self.persist();
            }
        }

        if self.resizing_sidebar {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            if let Some(pos) = hover_pos {
                self.state.sidebar_width = (pos.x - screen.min.x).round().clamp(220.0, 360.0);
            }
            ctx.request_repaint();
            if !any_down {
                self.resizing_sidebar = false;
                self.persist();
            }
        }

        if self.resizing_split {
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            if let Some(pos) = hover_pos {
                let r = self.last_viewport_logical_rect;
                if r.width() > 200.0 {
                    let ratio = (pos.x - r.min.x) / r.width();
                    self.state.split_ratio = ratio.clamp(0.25, 0.75);
                }
            }
            ctx.request_repaint();
            if !any_down {
                self.resizing_split = false;
                self.persist();
            }
        }

        let content_left = screen.min.x + current_rail_w;
        let content_right = screen.max.x;
        let content_w = (content_right - content_left).max(120.0);
        let zone_min = content_left + content_w * 0.25;
        let zone_max = content_left + content_w * 0.75;
        let trigger_y = if self.top_bar_open {
            screen.min.y + 24.0
        } else {
            screen.min.y + 10.0
        };
        let in_top_center_zone = hover_pos
            .is_some_and(|pos| pos.y <= trigger_y && pos.x >= zone_min && pos.x <= zone_max);

        if !self.top_bar_open
            && in_top_center_zone
            && !on_resize_edge
            && !self.resizing_sidebar
            && !self.resizing_split
            && self.dragging_tab.is_none()
            && !any_down
        {
            self.top_bar_open = true;
            self.top_bar_left_at = None;
            self.top_bar_opened_at = Some(Instant::now());
            ctx.request_repaint();
        }
        let vane_fg = is_vane_process_foreground();
        let in_top_right_ai_zone = hover_pos.is_some_and(|pos| {
            pos.x >= screen.max.x - 220.0
                && pos.x <= screen.max.x - 4.0
                && pos.y >= screen.min.y
                && pos.y <= screen.min.y + 46.0
        });
        if !self.state.enable_vane_ai || !vane_fg || is_minimized {
            self.ai_bar_open = false;
            self.ai_island_open = false;
            self.ai_popup_hovered = false;
            self.ai_popup_focused = false;
            if !self.state.enable_vane_ai {
                self.state.ai_panel_open = false;
            }
            self.ai_bar_left_at = None;
        } else if in_top_right_ai_zone
            || self.ai_popup_hovered
            || self.ai_popup_focused
            || self.ai_island_open
        {
            self.ai_bar_open = true;
            self.ai_bar_left_at = None;
        } else if self.ai_bar_open {
            let started = self.ai_bar_left_at.get_or_insert_with(Instant::now);
            if started.elapsed() >= Duration::from_millis(900) {
                self.ai_bar_open = false;
                self.ai_bar_left_at = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(90));
            }
        }
        let is_root_focused = vane_fg;

        self.handle_shortcuts(ctx, frame, is_maximized);
        self.drain_events(ctx, frame);

        // True edge-to-edge HTML5 video fullscreen (YouTube, Netflix, Twitch, etc.)
        if let Some(fs_id) = self.fullscreen_tab {
            self.engine.hide_docked_devtools();
            configure_fullscreen_window_frame(frame);
            let ppp = ctx.pixels_per_point();
            let full_rect = ContentRect::from_logical(
                screen.min.x,
                screen.min.y,
                screen.width(),
                screen.height(),
                ppp,
            );
            self.last_pane_rect = full_rect;
            let cef_owns_fs = self.cef_osr.as_ref().is_some_and(|c| c.has_tab(fs_id));
            if cef_owns_fs {
                let fs_url = self
                    .tab_index(fs_id)
                    .map(|i| self.state.tabs[i].url.clone())
                    .unwrap_or_default();
                let fs_palette = theme::palette_with_style(
                    self.state.theme,
                    self.state.accent,
                    &self.state.custom_accent_hex,
                    &self.state.custom_sidebar_hex,
                    &self.state.custom_tab_hex,
                    &self.state.custom_handle_hex,
                    self.state.window_surface_style,
                );
                self.visible_cef_tabs.clear();
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(0))
                    .show(ctx, |ui| {
                        self.paint_cef_osr_canvas(ui, fs_palette, ppp, fs_id, &fs_url, screen, true);
                    });
                if let Some(pid) = self.pip_tab_id {
                    if !self.visible_cef_tabs.contains(&pid) {
                        let meta = self
                            .tab_index(pid)
                            .map(|i| (self.state.tabs[i].url.clone(), self.state.tabs[i].is_private));
                        if let (Some((pu, pp)), Some(ref mut cef)) = (meta, self.cef_osr.as_mut()) {
                            cef.ensure_tab(
                        pid,
                        &pu,
                        pp,
                        self.pip_size.x,
                        self.pip_size.y,
                        ctx.pixels_per_point().max(1.0),
                    );
                            self.visible_cef_tabs.push(pid);
                        }
                    }
                }
                if let Some(ref mut cef) = self.cef_osr {
                    cef.sync_visible_tabs(&self.visible_cef_tabs);
                }
            } else {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(0))
                    .show(ctx, |_ui| {});
                self.engine.sync_fullscreen_pane(fs_id, frame, full_rect);
            }
            return;
        }

        if self.last_suspend_check.elapsed() >= Duration::from_secs(30) {
            self.last_suspend_check = Instant::now();
            self.run_idle_suspension(false);
        }

        let p = theme::palette_with_style(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
            &self.state.custom_sidebar_hex,
            &self.state.custom_tab_hex,
            &self.state.custom_handle_hex,
            self.state.window_surface_style,
        );
        let style_key = (self.state.window_surface_style, self.dark_mode());
        if self.surface_style_applied != Some(style_key) {
            theme::apply_with_style(
                ctx,
                self.state.theme,
                self.state.accent,
                &self.state.custom_accent_hex,
                &self.state.custom_sidebar_hex,
                &self.state.custom_tab_hex,
                &self.state.custom_handle_hex,
                self.state.window_surface_style,
            );
            apply_window_surface_style(
                frame,
                self.state.window_surface_style,
                self.dark_mode(),
                [p.accent.r(), p.accent.g(), p.accent.b()],
            );
            self.surface_style_applied = Some(style_key);
        }
        let focused_id = self.focused_tab_id();
        let (can_back, can_fwd, current_url) = self
            .tab_index(focused_id)
            .map(|i| {
                let t = &self.state.tabs[i];
                (t.can_go_back(), t.can_go_forward(), t.url.clone())
            })
            .unwrap_or((false, false, "vane://newtab".to_string()));

        // Thin top-bezel drag outside top-center search trigger
        let margin_top: i8 = if is_maximized { 4 } else { 8 };
        if !is_maximized
            && !on_resize_edge
            && !self.resizing_sidebar
            && !self.resizing_split
            && !self.top_bar_open
            && self.dragging_tab.is_none()
        {
            if let Some(pos) = hover_pos {
                if pos.y > screen.min.y + 4.0
                    && pos.y <= screen.min.y + margin_top as f32
                    && !in_top_center_zone
                {
                    if double_clicked {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                    } else if primary_pressed {
                        self.begin_drag(frame);
                    }
                }
            }
        }

        // Unified seamless Arc-tinted left sidebar + 6px splitter (crisp 1-frame switch, zero WebView2 tearing)
        if sidebar_visible {
            let active_w = self.state.sidebar_width.clamp(220.0, 360.0);
            egui::SidePanel::left("arc_sidebar")
                .resizable(false)
                .exact_width(active_w)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.frame_bg).inner_margin(egui::Margin {
                    left: 11,
                    right: 7,
                    top: 10,
                    bottom: 9,
                }))
                .show(ctx, |ui| {
                    self.draw_sidebar(
                        ui,
                        ctx,
                        p,
                        frame,
                        focused_id,
                        &current_url,
                        can_back,
                        can_fwd,
                        is_maximized,
                        on_resize_edge,
                    );
                });

            egui::SidePanel::left("sidebar_splitter")
                .resizable(false)
                .exact_width(6.0)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.frame_bg)
                        .inner_margin(egui::Margin::same(0)),
                )
                .show(ctx, |ui| {
                    let s_rect = ui.available_rect_before_wrap();
                    let s_resp = ui.allocate_rect(s_rect, egui::Sense::click_and_drag());
                    let hov_t = motion::hover_t(
                        ctx,
                        egui::Id::new("splitter_hov"),
                        s_resp.hovered() || self.resizing_sidebar,
                    );
                    if s_resp.hovered() || self.resizing_sidebar {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    if hov_t > 0.01 {
                        let cx = s_rect.center().x;
                        ui.painter().line_segment(
                            [
                                egui::pos2(cx, s_rect.min.y + 14.0),
                                egui::pos2(cx, s_rect.max.y - 14.0),
                            ],
                            egui::Stroke::new(2.0_f32, p.accent.gamma_multiply(hov_t)),
                        );
                    }
                    if !on_resize_edge && s_resp.is_pointer_button_down_on() && primary_pressed {
                        self.resizing_sidebar = true;
                    }
                });
        } else {
            // 40px collapsed Arc rail with responsive caption buttons, tap-to-maximize grip square, and lower '...' popup button
            egui::SidePanel::left("sidebar_rail")
                .resizable(false)
                .exact_width(40.0)
                .show_separator_line(false)
                .frame(egui::Frame::new().fill(p.frame_bg).inner_margin(egui::Margin {
                    left: 5,
                    right: 5,
                    top: 10,
                    bottom: 12,
                }))
                .show(ctx, |ui| {
                    let mut hover_sidebar_logo = false;
                    let mut tab_zone_bottom = screen.min.y + 128.0;

                    ui.vertical_centered(|ui| {
                        ui.spacing_mut().item_spacing.y = 5.0;
                        let sb_resp = draw_nav_icon_btn(
                            ui,
                            NavIcon::Sidebar,
                            true,
                            self.rail_tabs_hover,
                            p,
                            None,
                        );
                        hover_sidebar_logo = sb_resp.hovered();
                        if sb_resp.clicked() {
                            self.state.sidebar_open = true;
                            self.rail_tabs_hover = false;
                            self.rail_tabs_left_at = None;
                            self.rail_more_open = false;
                            self.persist();
                        }
                        if draw_nav_icon_btn(ui, NavIcon::Back, can_back, false, p, None).clicked()
                        {
                            self.go_back(focused_id, frame);
                        }
                        if draw_nav_icon_btn(ui, NavIcon::Forward, can_fwd, false, p, None)
                            .clicked()
                        {
                            self.go_forward(focused_id, frame);
                        }
                        if draw_nav_icon_btn(ui, NavIcon::Reload, true, false, p, None).clicked() {
                            if self.engine.needs_fresh_reload(focused_id) {
                                self.reload_tab_fresh(focused_id, frame);
                            } else {
                                let data = self.build_internal_data();
                                self.engine.reload(focused_id, &current_url, &data);
                            }
                        }

                        // Pin bottom toolbar box to exact bottom of rail (accounting for optional Media + Acoustics pills)
                        let rail_area = ui.available_rect_before_wrap();
                        let rail_media = if self.state.show_media_pill {
                            self.active_media_tab()
                        } else {
                            None
                        };
                        let base_lower_h = 28.0 + 5.0 + 1.0 + 5.0 + (28.0 * 3.0) + (5.0 * 2.0) + 6.0;
                        let media_extra_h = if rail_media.is_some() { 28.0 + 5.0 + 26.0 + 5.0 } else { 0.0 };
                        let total_lower_h = base_lower_h + media_extra_h;
                        let lower_top = (rail_area.max.y - total_lower_h).max(rail_area.min.y + 44.0);
                        let rail_t = motion::snappy_pop_t(
                            ctx,
                            egui::Id::new("rail_tabs_anim"),
                            self.rail_tabs_hover,
                        );
                        let mut grip_top = rail_area.min.y;
                        if rail_t > 0.02 {
                            ui.add_space(4.0);
                            let (dr, _) = ui
                                .allocate_exact_size(egui::vec2(20.0, 1.0), egui::Sense::hover());
                            ui.painter().line_segment(
                                [
                                    egui::pos2(dr.min.x, dr.center().y),
                                    egui::pos2(dr.max.x, dr.center().y),
                                ],
                                egui::Stroke::new(1.0_f32, p.hairline.gamma_multiply(rail_t)),
                            );
                            ui.add_space(4.0);

                            let max_tabs_space = (lower_top - ui.cursor().min.y - 84.0).max(0.0);
                            let max_rail_tabs = ((max_tabs_space / 31.0).floor() as usize).min(6);
                            let mut rail_switch: Option<u64> = None;
                            let mut rail_close: Option<u64> = None;
                            let mut rail_new_tab = false;

                            let rail_tabs: Vec<(u64, String, String, bool, bool)> = self
                                .state
                                .tabs
                                .iter()
                                .take(max_rail_tabs)
                                .map(|t| (t.id, t.title.clone(), t.url.clone(), t.loading, t.is_private))
                                .collect();

                            for (tid, t_title, t_url, t_loading, t_private) in &rail_tabs {
                                let tid = *tid;
                                let is_active = tid == focused_id;
                                let (t_rect, t_resp) = ui.allocate_exact_size(
                                    egui::vec2(28.0, 26.0),
                                    egui::Sense::click(),
                                );
                                tab_zone_bottom = tab_zone_bottom.max(t_rect.max.y);
                                let slide_rect =
                                    t_rect.translate(egui::vec2(0.0, (1.0 - rail_t) * -4.0));
                                let mini_close_r = egui::Rect::from_center_size(
                                    egui::pos2(slide_rect.max.x - 1.5, slide_rect.min.y + 1.5),
                                    egui::vec2(12.0, 12.0),
                                );
                                let mc_resp = ui.interact(
                                    mini_close_r,
                                    ui.id().with(("rail_tab_close", tid)),
                                    egui::Sense::click(),
                                );
                                let r_ht = motion::snappy_hover_t(
                                    ctx,
                                    t_resp.id.with("rail_tab_h"),
                                    t_resp.hovered() || mc_resp.hovered() || is_active,
                                );
                                let fill = if is_active {
                                    p.accent_soft
                                } else {
                                    lerp_color(p.surface, p.surface_hover, r_ht)
                                }
                                .gamma_multiply(rail_t);
                                let border = if is_active {
                                    p.accent
                                } else {
                                    lerp_color(p.border, p.accent.gamma_multiply(0.5), r_ht)
                                }
                                .gamma_multiply(rail_t);
                                paint_elevated_pill(
                                    ui.painter(),
                                    slide_rect,
                                    7.0,
                                    fill,
                                    border,
                                    if is_active { rail_t * 0.45 } else { 0.0 },
                                );
                                if is_active {
                                    ui.painter().rect_stroke(
                                        slide_rect,
                                        7.0,
                                        egui::Stroke::new(1.5_f32, p.accent.gamma_multiply(rail_t)),
                                        egui::StrokeKind::Inside,
                                    );
                                    let bar_r = egui::Rect::from_center_size(
                                        egui::pos2(slide_rect.min.x - 4.2, slide_rect.center().y),
                                        egui::vec2(3.0, 15.0),
                                    );
                                    ui.painter().rect_filled(
                                        bar_r,
                                        1.5,
                                        p.accent.gamma_multiply(rail_t),
                                    );
                                }

                                let is_real_loading = *t_loading
                                    && !is_vane_url(t_url)
                                    && !t_url.starts_with("chrome-extension://");
                                if is_real_loading {
                                    ui.painter().circle_filled(
                                        slide_rect.center(),
                                        3.0,
                                        p.accent.gamma_multiply(rail_t),
                                    );
                                } else {
                                    paint_real_favicon(
                                        ui.painter(),
                                        slide_rect.center(),
                                        16.0,
                                        t_url,
                                        *t_private,
                                        &self.favicon_textures,
                                        &self.favicon_loader,
                                        &mut self.favicon_requested,
                                        p,
                                    );
                                }

                                // Mini close 'x' button on top-right of active/hovered rail tab
                                if is_active || t_resp.hovered() || mc_resp.hovered() {
                                    ui.painter().circle_filled(
                                        mini_close_r.center(),
                                        5.8,
                                        if mc_resp.hovered() {
                                            p.close_hover
                                        } else {
                                            p.surface_elevated
                                        },
                                    );
                                    ui.painter().circle_stroke(
                                        mini_close_r.center(),
                                        5.8,
                                        egui::Stroke::new(0.9_f32, p.border),
                                    );
                                    draw_close_x(
                                        ui.painter(),
                                        mini_close_r.center(),
                                        2.3,
                                        if mc_resp.hovered() {
                                            egui::Color32::WHITE
                                        } else {
                                            p.ink_muted
                                        },
                                    );
                                }
                                let t_resp = t_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                if t_resp.hovered() && !mc_resp.hovered() {
                                    self.hover_preview = Some(HoverPreview {
                                        title: t_title.clone(),
                                        subtitle: host_short(t_url),
                                        anchor_y: slide_rect.min.y,
                                        badge: if *t_private {
                                            Some("Private")
                                        } else if is_active {
                                            Some("Active")
                                        } else {
                                            None
                                        },
                                        tab_id: Some(tid),
                                        url: t_url.clone(),
                                    });
                                }
                                if mc_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    rail_close = Some(tid);
                                } else if t_resp.secondary_clicked() {
                                    // Unclipped floating action/context menu outside the 40px rail
                                    let root_origin = ctx
                                        .input(|i| i.viewport().inner_rect)
                                        .map(|r| r.min)
                                        .unwrap_or(egui::pos2(120.0, 80.0));
                                    let pos = egui::pos2(
                                        root_origin.x + 48.0,
                                        root_origin.y + slide_rect.min.y,
                                    );
                                    self.close_transient_overlays();
                                    self.tab_action_menu = Some((tid, pos));
                                    self.tab_action_opened_at = Some(Instant::now());
                                    self.tab_action_was_focused = false;
                                } else if t_resp.clicked() {
                                    if tid != focused_id {
                                        rail_switch = Some(tid);
                                    }
                                }
                            }

                            // Quick '+' New Tab button directly below tabs in hover mode
                            let (plus_rect, plus_resp) = ui.allocate_exact_size(
                                egui::vec2(28.0, 26.0),
                                egui::Sense::click(),
                            );
                            tab_zone_bottom = tab_zone_bottom.max(plus_rect.max.y);
                            let plus_slide =
                                plus_rect.translate(egui::vec2(0.0, (1.0 - rail_t) * -4.0));
                            let plus_hov = motion::snappy_hover_t(
                                ctx,
                                plus_resp.id.with("rail_plus_hov"),
                                plus_resp.hovered(),
                            );
                            if plus_hov > 0.01 {
                                ui.painter().rect_filled(
                                    plus_slide,
                                    7.0,
                                    p.surface_hover.gamma_multiply(rail_t * plus_hov),
                                );
                            }
                            ui.painter().rect_stroke(
                                plus_slide,
                                7.0,
                                egui::Stroke::new(
                                    1.0_f32,
                                    lerp_color(p.border, p.accent, plus_hov * 0.7)
                                        .gamma_multiply(rail_t),
                                ),
                                egui::StrokeKind::Inside,
                            );
                            draw_plus_icon(
                                ui.painter(),
                                plus_slide.center(),
                                4.5,
                                lerp_color(p.ink_muted, p.accent, plus_hov)
                                    .gamma_multiply(rail_t),
                            );
                            let plus_resp =
                                plus_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                            if plus_resp.hovered() {
                                self.hover_preview = Some(HoverPreview {
                                    title: "New Tab".to_string(),
                                    subtitle: "Ctrl+T".to_string(),
                                    anchor_y: plus_slide.min.y,
                                    badge: None,
                                    tab_id: None,
                                    url: String::new(),
                                });
                            }
                            if plus_resp.clicked() {
                                rail_new_tab = true;
                            }

                            if rail_new_tab {
                                let id = self.open_new_tab("vane://newtab", true);
                                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                            }
                            if let Some(id) = rail_close {
                                self.close_tab(id);
                            } else if let Some(id) = rail_switch {
                                self.switch_to_tab(id);
                                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                            }
                            grip_top = ui.cursor().min.y;
                        }

                        // Middle 3-dot drag pill: supports drag (3.5px threshold), double-click maximize, & first-launch click!
                        let free_h = (lower_top - grip_top).max(36.0);
                        let grip_area = egui::Rect::from_min_max(
                            egui::pos2(rail_area.min.x, grip_top + 6.0),
                            egui::pos2(rail_area.max.x, (lower_top - 6.0).max(grip_top + 36.0)),
                        );
                        let pill_h = free_h.clamp(48.0, 58.0);
                        let grip_rect =
                            egui::Rect::from_center_size(grip_area.center(), egui::vec2(32.0, pill_h));
                        let grip_resp = ui.interact(
                            grip_rect,
                            egui::Id::new("rail_center_grip_square"),
                            egui::Sense::click_and_drag(),
                        );
                        let pointer_in_grip = hover_pos.is_some_and(|pt| grip_rect.contains(pt));
                        let grip_t = motion::snappy_hover_t(
                            ctx,
                            egui::Id::new("rail_grip_hov"),
                            grip_resp.hovered() || grip_resp.is_pointer_button_down_on(),
                        );
                        if grip_resp.is_pointer_button_down_on() {
                            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                        } else if grip_resp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        if grip_t > 0.01 {
                            ui.painter().rect_filled(
                                grip_rect,
                                9.0,
                                lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, grip_t),
                            );
                        }
                        let grip_color = lerp_color(p.border, p.ink_muted, grip_t);
                        let gc = grip_rect.center();
                        for dy in [-8.0_f32, 0.0, 8.0] {
                            ui.painter().circle_filled(
                                egui::pos2(gc.x, gc.y + dy),
                                1.75,
                                grip_color,
                            );
                        }
                        if primary_pressed && (grip_resp.is_pointer_button_down_on() || pointer_in_grip) {
                            focus_native_window(frame);
                            let is_dbl = grip_resp.double_clicked()
                                || self
                                    .grip_last_click_at
                                    .is_some_and(|t| t.elapsed() <= Duration::from_millis(380));
                            if is_dbl {
                                self.grip_press_origin = None;
                                self.grip_drag_triggered = false;
                                self.grip_last_click_at = None;
                                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                            } else {
                                self.grip_last_click_at = Some(Instant::now());
                                self.grip_press_origin = hover_pos;
                                self.grip_drag_triggered = false;
                            }
                        } else if grip_resp.double_clicked() {
                            self.grip_press_origin = None;
                            self.grip_drag_triggered = false;
                            self.grip_last_click_at = None;
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                        } else if any_down && !self.grip_drag_triggered {
                            if let (Some(origin), Some(cur)) = (self.grip_press_origin, hover_pos) {
                                if cur.distance(origin) >= 3.5 {
                                    self.grip_drag_triggered = true;
                                    self.grip_press_origin = None;
                                    self.grip_last_click_at = None;
                                    self.begin_drag(frame);
                                }
                            }
                        }

                        // Fixed bottom toolbar box anchored flush to rail bottom with exact reserved height
                        let lower_rect = egui::Rect::from_min_max(
                            egui::pos2(rail_area.min.x, lower_top),
                            rail_area.max,
                        );
                        let lower_builder = egui::UiBuilder::new().max_rect(lower_rect);
                        ui.scope_builder(lower_builder, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.spacing_mut().item_spacing.y = 5.0;
                                {
                                    let active_dls: Vec<&DownloadEntry> = self
                                        .state
                                        .downloads
                                        .iter()
                                        .filter(|d| d.status == DownloadStatus::InProgress)
                                        .collect();
                                    let dl_active = !active_dls.is_empty();
                                    if dl_active || self.downloads_popover_open {
                                        let (dr, dresp, dic) = widgets::vane_rail_pill_button(
                                            ui,
                                            ctx,
                                            egui::Id::new("rail_dl_pill"),
                                            28.0,
                                            self.downloads_popover_open,
                                            p,
                                        );
                                        if dl_active {
                                            let pulse = motion::smooth_value(
                                                ctx,
                                                egui::Id::new("rail_dl_prog"),
                                                ((self.state.downloads.iter().filter(|d| d.status == DownloadStatus::InProgress).map(|d| if d.total_bytes > 0 { d.received_bytes as f32 / d.total_bytes as f32 } else { 0.45 }).sum::<f32>()) / active_dls.len().max(1) as f32).clamp(0.15, 0.96),
                                                0.18,
                                            );
                                            let r_ring = 11.5_f32;
                                            let start_a = -std::f32::consts::FRAC_PI_2;
                                            let end_a = start_a + std::f32::consts::TAU * pulse;
                                            let pts: Vec<egui::Pos2> = (0..=20)
                                                .map(|i| {
                                                    let a = start_a + (end_a - start_a) * (i as f32 / 20.0);
                                                    egui::pos2(dr.center().x + a.cos() * r_ring, dr.center().y + a.sin() * r_ring)
                                                })
                                                .collect();
                                            ui.painter().circle_stroke(dr.center(), r_ring, egui::Stroke::new(1.8_f32, p.border));
                                            ui.painter().add(egui::Shape::line(pts, egui::Stroke::new(2.0_f32, p.accent)));
                                        }
                                        draw_download_icon(ui.painter(), dr.center(), if dl_active { p.accent } else { dic });
                                        if active_dls.len() >= 2 {
                                            let bc = egui::pos2(dr.max.x - 4.0, dr.min.y + 4.0);
                                            ui.painter().circle_filled(bc, 6.2, p.accent);
                                            ui.painter().text(bc, egui::Align2::CENTER_CENTER, active_dls.len().to_string(), egui::FontId::proportional(8.6), p.accent_on);
                                        }
                                        if dresp.hovered() {
                                            let sub = if dl_active {
                                                let bytes: u64 = active_dls.iter().map(|d| d.received_bytes).sum();
                                                format!("{} downloading · {} · Click for History", active_dls.len(), format_bytes(bytes))
                                            } else {
                                                "Downloads & History".to_string()
                                            };
                                            self.hover_preview = Some(HoverPreview {
                                                title: "Downloads".to_string(),
                                                subtitle: sub,
                                                anchor_y: dr.min.y,
                                                badge: if dl_active { Some("Active") } else { None },
                                                tab_id: None,
                                                url: String::new(),
                                            });
                                        }
                                        if dresp.clicked() {
                                            self.toggle_downloads_popover();
                                        }
                                    }
                                }
                                if let Some((mtab_id, minfo)) = rail_media {
                                    let (mr, mresp, ic) = widgets::vane_rail_pill_button(
                                        ui,
                                        ctx,
                                        egui::Id::new("rail_media_pill"),
                                        28.0,
                                        minfo.playing,
                                        p,
                                    );
                                    if minfo.playing {
                                        draw_pause_icon(ui.painter(), mr.center(), ic);
                                    } else {
                                        draw_play_icon(ui.painter(), mr.center(), ic);
                                    }
                                    if mresp.hovered() {
                                        self.hover_preview = Some(HoverPreview {
                                            title: strip_title_badge(&minfo.title),
                                            subtitle: "Click: Play/Pause · Right-click: PiP".to_string(),
                                            anchor_y: mr.min.y,
                                            badge: Some(if minfo.playing { "Playing" } else { "Paused" }),
                                            tab_id: None,
                                            url: String::new(),
                                        });
                                    }
                                    if mresp.secondary_clicked() {
                                        self.media_toggle_pip(mtab_id);
                                    } else if mresp.clicked() {
                                        self.media_toggle_play(mtab_id);
                                    }
                                    // Vane Acoustics quick button in collapsed hover rail
                                    if self.state.enable_vane_acoustics {
                                        let ac_on = self.acoustics_popover_open
                                            || self.state.audio_boost_pct > 100
                                            || self.state.audio_spatial_mode != AudioSpatialMode::Off;
                                        let (ar, aresp, aic) = widgets::vane_rail_pill_button(
                                            ui,
                                            ctx,
                                            egui::Id::new("rail_acoustics_pill"),
                                            26.0,
                                            ac_on,
                                            p,
                                        );
                                        draw_acoustics_icon(ui.painter(), ar.center(), 11.0, aic);
                                        if aresp.hovered() {
                                            self.hover_preview = Some(HoverPreview {
                                                title: "Vane Acoustics".to_string(),
                                                subtitle: format!(
                                                    "Boost {}% · {}",
                                                    self.state.audio_boost_pct,
                                                    self.state.audio_spatial_mode.short_label()
                                                ),
                                                anchor_y: ar.min.y,
                                                badge: if ac_on { Some("Active") } else { None },
                                                tab_id: None,
                                                url: String::new(),
                                            });
                                        }
                                        if aresp.clicked() {
                                            self.acoustics_popover_open = !self.acoustics_popover_open;
                                            if self.acoustics_popover_open {
                                                self.shield_popover_open = false;
                                                self.acoustics_opened_at = Some(Instant::now());
                                                self.acoustics_was_focused = false;
                                            }
                                        }
                                    }
                                }
                                let (more_r, more_resp) = ui.allocate_exact_size(
                                    egui::vec2(28.0, 28.0),
                                    egui::Sense::click(),
                                );
                                if more_resp.hovered() {
                                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                let mt = motion::snappy_hover_t(
                                    ctx,
                                    egui::Id::new("rail_more_hov"),
                                    more_resp.hovered() || self.rail_more_open,
                                );
                                if mt > 0.01 {
                                    ui.painter().rect_filled(
                                        more_r,
                                        8.0,
                                        lerp_color(
                                            egui::Color32::TRANSPARENT,
                                            if self.rail_more_open {
                                                p.surface_active
                                            } else {
                                                p.surface_hover
                                            },
                                            mt,
                                        ),
                                    );
                                }
                                draw_more_dots_icon(
                                    ui.painter(),
                                    more_r.center(),
                                    if self.rail_more_open {
                                        p.accent
                                    } else {
                                        lerp_color(p.ink_muted, p.ink, mt)
                                    },
                                );
                                if more_resp.clicked() {
                                    let next = !self.rail_more_open;
                                    self.close_transient_overlays();
                                    self.rail_more_open = next;
                                    if next {
                                        self.popover_opened_at = Some(Instant::now());
                                        self.popover_was_focused = false;
                                    }
                                }

                                ui.add_space(1.0);

                                if draw_win_caption_btn(ui, WinBtn::Minimize, 30.0, 28.0, p)
                                    .clicked()
                                {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                                }
                                if draw_win_caption_btn(
                                    ui,
                                    WinBtn::Maximize { is_maximized },
                                    30.0,
                                    28.0,
                                    p,
                                )
                                .clicked()
                                {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(
                                        !is_maximized,
                                    ));
                                }
                                if draw_win_caption_btn(ui, WinBtn::Close, 30.0, 28.0, p).clicked()
                                {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });
                        });
                    });

                    if hover_sidebar_logo || self.tab_action_menu.is_some() {
                        self.rail_tabs_hover = true;
                        self.rail_tabs_left_at = None;
                    } else if self.rail_tabs_hover {
                        let in_rail_tabs = hover_pos.is_some_and(|pos| {
                            pos.x <= screen.min.x + 42.0 && pos.y <= tab_zone_bottom + 8.0
                        });
                        if in_rail_tabs {
                            self.rail_tabs_left_at = None;
                        } else {
                            let started = self.rail_tabs_left_at.get_or_insert_with(Instant::now);
                            if started.elapsed() >= Duration::from_millis(100) {
                                self.rail_tabs_hover = false;
                                self.rail_tabs_left_at = None;
                                ctx.request_repaint();
                            } else {
                                ctx.request_repaint_after(Duration::from_millis(50));
                            }
                        }
                    }
                });
        }

        // Framed full-height vEngine viewport on seamless frame_bg
        self.visible_cef_tabs.clear();
        let mut visible_panes: Vec<(u64, ContentRect)> = Vec::new();
        let mut retry_tab: Option<u64> = None;
        let mut home_tab: Option<u64> = None;

        let margin_right: i8 = if is_maximized { 4 } else { 8 };
        let margin_bottom: i8 = if is_maximized { 4 } else { 8 };

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.frame_bg).inner_margin(egui::Margin {
                left: 0,
                right: margin_right,
                top: margin_top,
                bottom: margin_bottom,
            }))
            .show(ctx, |ui| {
                let avail_full = ui.available_rect_before_wrap();
                let ppp = ctx.pixels_per_point();

                // Right-side Gemini AI & Google Lens Side Panel
                let ai_gutter = 8.0_f32;
                let avail = if self.state.enable_vane_ai && self.state.ai_panel_open && avail_full.width() > 620.0 {
                    let ai_w = self
                        .state
                        .ai_panel_width
                        .clamp(320.0, (avail_full.width() * 0.48).max(320.0));
                    let left_w = (avail_full.width() - ai_w - ai_gutter).max(260.0);
                    let web_rect = egui::Rect::from_min_size(
                        avail_full.min,
                        egui::vec2(left_w, avail_full.height()),
                    );
                    let g_rect = egui::Rect::from_min_size(
                        egui::pos2(web_rect.max.x, avail_full.min.y),
                        egui::vec2(ai_gutter, avail_full.height()),
                    );
                    let ai_outer = egui::Rect::from_min_size(
                        egui::pos2(g_rect.max.x, avail_full.min.y),
                        egui::vec2(ai_w, avail_full.height()),
                    );

                    // Resize handle between main webpage and AI panel
                    let g_resp = ui
                        .interact(g_rect, egui::Id::new("ai_panel_divider"), egui::Sense::click_and_drag())
                        .on_hover_text("Drag to resize AI panel");
                    if g_resp.hovered() || self.resizing_ai_panel {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    if g_resp.is_pointer_button_down_on() && primary_pressed {
                        self.resizing_ai_panel = true;
                    }
                    let g_bar = egui::Rect::from_center_size(g_rect.center(), egui::vec2(3.5, 42.0));
                    ui.painter().rect_filled(
                        g_bar,
                        2.0,
                        if g_resp.hovered() || self.resizing_ai_panel { p.accent } else { p.border },
                    );

                    // Right-side AI card chrome + header
                    ui.painter().rect_filled(ai_outer, 10.0, p.canvas);
                    let ai_hdr_h = 34.0_f32;
                    let ai_hdr = egui::Rect::from_min_size(
                        egui::pos2(ai_outer.min.x + 1.0, ai_outer.min.y + 1.0),
                        egui::vec2((ai_w - 2.0).max(80.0), ai_hdr_h),
                    );
                    ui.painter().rect_filled(ai_hdr, 0.0, p.surface);
                    ui.painter().line_segment(
                        [egui::pos2(ai_hdr.min.x, ai_hdr.max.y), egui::pos2(ai_hdr.max.x, ai_hdr.max.y)],
                        egui::Stroke::new(1.0_f32, p.hairline),
                    );
                    draw_sparkle_icon(
                        ui.painter(),
                        egui::pos2(ai_hdr.min.x + 16.0, ai_hdr.center().y),
                        5.6,
                        p.accent,
                    );
                    let is_lens = self.ai_panel_url.contains("lens.google.com");
                    ui.painter().text(
                        egui::pos2(ai_hdr.min.x + 28.0, ai_hdr.center().y),
                        egui::Align2::LEFT_CENTER,
                        if is_lens { "Google Lens" } else { "Gemini AI" },
                        egui::FontId::proportional(12.2),
                        p.ink,
                    );

                    // Header actions: Gemini Home, Google Lens, Close
                    let btn_close = egui::Rect::from_center_size(
                        egui::pos2(ai_hdr.max.x - 16.0, ai_hdr.center().y),
                        egui::vec2(22.0, 22.0),
                    );
                    let cr = ui.interact(btn_close, egui::Id::new("ai_hdr_close"), egui::Sense::click());
                    if cr.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(btn_close, 6.0, p.surface_hover);
                    }
                    draw_close_x(ui.painter(), btn_close.center(), 3.4, if cr.hovered() { p.ink } else { p.ink_muted });
                    if cr.on_hover_text("Close AI panel").clicked() {
                        self.state.ai_panel_open = false;
                        self.persist();
                    }

                    let btn_lens = egui::Rect::from_center_size(
                        egui::pos2(ai_hdr.max.x - 42.0, ai_hdr.center().y),
                        egui::vec2(24.0, 22.0),
                    );
                    let lr = ui.interact(btn_lens, egui::Id::new("ai_hdr_lens"), egui::Sense::click());
                    if lr.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if lr.hovered() || is_lens {
                        ui.painter().rect_filled(btn_lens, 6.0, if is_lens { p.accent_soft } else { p.surface_hover });
                    }
                    draw_lens_icon(ui.painter(), btn_lens.center(), if is_lens { p.accent } else { p.ink_muted });
                    if lr.on_hover_text("Open Google Lens (Visual Search)").clicked() {
                        self.ai_panel_url = GOOGLE_LENS_URL.to_string();
                        if self.engine.has_tab(AI_SIDEBAR_TAB_ID) {
                            let data = self.build_internal_data_for(false);
                            let _ = self.engine.navigate(
                                AI_SIDEBAR_TAB_ID,
                                GOOGLE_LENS_URL,
                                frame,
                                self.last_pane_rect,
                                &self.extensions,
                                &self.state.shield,
                                &data,
                                1.0,
                                false,
                            );
                        }
                    }

                    let btn_gem = egui::Rect::from_center_size(
                        egui::pos2(ai_hdr.max.x - 68.0, ai_hdr.center().y),
                        egui::vec2(24.0, 22.0),
                    );
                    let gr = ui.interact(btn_gem, egui::Id::new("ai_hdr_gem"), egui::Sense::click());
                    if gr.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if gr.hovered() || !is_lens {
                        ui.painter().rect_filled(btn_gem, 6.0, if !is_lens { p.accent_soft } else { p.surface_hover });
                    }
                    draw_sparkle_icon(ui.painter(), btn_gem.center(), 4.6, if !is_lens { p.accent } else { p.ink_muted });
                    if gr.on_hover_text("Open Gemini AI").clicked() {
                        self.ai_panel_url = GEMINI_URL.to_string();
                        if self.engine.has_tab(AI_SIDEBAR_TAB_ID) {
                            let data = self.build_internal_data_for(false);
                            let _ = self.engine.navigate(
                                AI_SIDEBAR_TAB_ID,
                                GEMINI_URL,
                                frame,
                                self.last_pane_rect,
                                &self.extensions,
                                &self.state.shield,
                                &data,
                                1.0,
                                false,
                            );
                        }
                    }

                    let ai_body = egui::Rect::from_min_size(
                        egui::pos2(ai_outer.min.x + 1.0, ai_hdr.max.y),
                        egui::vec2((ai_w - 2.0).max(80.0), (ai_outer.height() - ai_hdr_h - 2.0).max(60.0)),
                    );
                    let ai_content_rect = ContentRect::from_logical(
                        ai_body.min.x,
                        ai_body.min.y,
                        ai_body.width(),
                        ai_body.height(),
                        ppp,
                    );
                    if !self.engine.has_tab(AI_SIDEBAR_TAB_ID) {
                        let data = self.build_internal_data_for(false);
                        let _ = self.engine.open_tab(
                            AI_SIDEBAR_TAB_ID,
                            &self.ai_panel_url,
                            frame,
                            ai_content_rect,
                            &self.extensions,
                            &self.state.shield,
                            &data,
                            1.0,
                            false,
                        );
                        self.last_ai_panel_url = self.ai_panel_url.clone();
                    }
                    if let Some(post_html) = self.pending_lens_post_html.take() {
                        self.engine.load_html_tab(AI_SIDEBAR_TAB_ID, &post_html);
                        self.last_ai_panel_url = "lens_post".to_string();
                    } else if self.last_ai_panel_url != self.ai_panel_url {
                        let data = self.build_internal_data_for(false);
                        let _ = self.engine.navigate(
                            AI_SIDEBAR_TAB_ID,
                            &self.ai_panel_url,
                            frame,
                            ai_content_rect,
                            &self.extensions,
                            &self.state.shield,
                            &data,
                            1.0,
                            false,
                        );
                        self.last_ai_panel_url = self.ai_panel_url.clone();
                    }
                    visible_panes.push((AI_SIDEBAR_TAB_ID, ai_content_rect));

                    ui.painter().rect_stroke(
                        ai_outer,
                        10.0,
                        egui::Stroke::new(1.0_f32, p.border),
                        egui::StrokeKind::Inside,
                    );

                    web_rect
                } else {
                    avail_full
                };
                // Docked In-Window vEngine DevTools (same browser window!)
                let avail = if self.devtools_open && avail.height() > 260.0 && avail.width() > 420.0 {
                    let dt_bottom = self.state.devtools_dock_bottom;
                    let dt_gutter = 6.0_f32;
                    let (page_r, g_r, dt_r) = if dt_bottom {
                        let dt_h = self.devtools_size.clamp(160.0, (avail.height() * 0.55).max(160.0));
                        let top_h = (avail.height() - dt_h - dt_gutter).max(120.0);
                        (
                            egui::Rect::from_min_size(avail.min, egui::vec2(avail.width(), top_h)),
                            egui::Rect::from_min_size(egui::pos2(avail.min.x, avail.min.y + top_h), egui::vec2(avail.width(), dt_gutter)),
                            egui::Rect::from_min_size(egui::pos2(avail.min.x, avail.min.y + top_h + dt_gutter), egui::vec2(avail.width(), dt_h)),
                        )
                    } else {
                        let dt_w = self.devtools_size.clamp(280.0, (avail.width() * 0.52).max(280.0));
                        let left_w = (avail.width() - dt_w - dt_gutter).max(220.0);
                        (
                            egui::Rect::from_min_size(avail.min, egui::vec2(left_w, avail.height())),
                            egui::Rect::from_min_size(egui::pos2(avail.min.x + left_w, avail.min.y), egui::vec2(dt_gutter, avail.height())),
                            egui::Rect::from_min_size(egui::pos2(avail.min.x + left_w + dt_gutter, avail.min.y), egui::vec2(dt_w, avail.height())),
                        )
                    };
                    let g_resp = ui.interact(g_r, egui::Id::new("dt_divider"), egui::Sense::click_and_drag());
                    if g_resp.hovered() || self.resizing_devtools {
                        ctx.set_cursor_icon(if dt_bottom {
                            egui::CursorIcon::ResizeVertical
                        } else {
                            egui::CursorIcon::ResizeHorizontal
                        });
                    }
                    if g_resp.is_pointer_button_down_on() && primary_pressed {
                        self.resizing_devtools = true;
                    }
                    if self.resizing_devtools {
                        if let Some(pos) = hover_pos {
                            self.devtools_size = if dt_bottom {
                                (avail.max.y - pos.y).clamp(160.0, 520.0)
                            } else {
                                (avail.max.x - pos.x).clamp(280.0, 620.0)
                            };
                        }
                        if !any_down {
                            self.resizing_devtools = false;
                        }
                    }
                    self.render_docked_devtools(ui, ctx, dt_r, p, focused_id, frame);
                    page_r
                } else {
                    self.engine.hide_docked_devtools();
                    avail
                };
                self.last_viewport_logical_rect = avail;

                if self.state.split_view.enabled {
                    let primary_id = self.state.active_tab_id;
                    let sec_id = self.state.split_view.secondary_tab_id;
                    let gutter = 12.0_f32;
                    let header_h = 32.0_f32;
                    let ratio = self.state.split_ratio.clamp(0.25, 0.75);
                    let left_w = ((avail.width() - gutter) * ratio).round().max(120.0);
                    let right_w = (avail.width() - gutter - left_w).max(120.0);

                    let left_outer =
                        egui::Rect::from_min_size(avail.min, egui::vec2(left_w, avail.height()));
                    let div_rect = egui::Rect::from_min_size(
                        egui::pos2(left_outer.max.x, avail.min.y),
                        egui::vec2(gutter, avail.height()),
                    );
                    let right_outer = egui::Rect::from_min_size(
                        egui::pos2(div_rect.max.x, avail.min.y),
                        egui::vec2(right_w, avail.height()),
                    );

                    let left_focused = self.state.split_view.focused_pane == PaneFocus::Primary;
                    let right_focused = self.state.split_view.focused_pane == PaneFocus::Secondary;
                    let mut do_swap = false;
                    let mut close_pane: Option<PaneFocus> = None;

                    ui.painter().rect_filled(left_outer, 10.0, p.canvas);
                    let left_header = egui::Rect::from_min_size(
                        egui::pos2(left_outer.min.x + 1.0, left_outer.min.y + 1.0),
                        egui::vec2((left_w - 2.0).max(40.0), header_h),
                    );
                    self.draw_pane_header(
                        ui,
                        p,
                        left_header,
                        primary_id,
                        PaneFocus::Primary,
                        true,
                        &mut do_swap,
                        &mut close_pane,
                    );
                    let left_body = egui::Rect::from_min_size(
                        egui::pos2(left_outer.min.x + 1.0, left_header.max.y),
                        egui::vec2(
                            (left_w - 2.0).max(40.0),
                            (avail.height() - header_h - 2.0).max(40.0),
                        ),
                    );
                    ui.painter().rect_filled(left_body, 0.0, p.canvas);
                    self.render_pane(
                        ui,
                        frame,
                        p,
                        ppp,
                        primary_id,
                        left_body,
                        left_focused,
                        &mut visible_panes,
                        &mut retry_tab,
                        &mut home_tab,
                    );
                    ui.painter().rect_stroke(
                        left_outer,
                        10.0,
                        egui::Stroke::new(
                            if left_focused { 1.25_f32 } else { 1.0_f32 },
                            if left_focused {
                                lerp_color(p.border, p.accent, 0.45)
                            } else {
                                p.border
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );

                    // Calm minimal center resize handle
                    let div_resp = ui
                        .interact(
                            div_rect,
                            egui::Id::new("split_center_divider"),
                            egui::Sense::click_and_drag(),
                        )
                        .on_hover_text("Drag to resize · Double-click to reset");
                    if div_resp.hovered() || self.resizing_split {
                        ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    if div_resp.double_clicked() {
                        self.state.split_ratio = 0.5;
                        self.persist();
                    } else if div_resp.is_pointer_button_down_on() && primary_pressed {
                        self.resizing_split = true;
                    }

                    let div_ht = motion::hover_t(
                        ctx,
                        egui::Id::new("split_div_hov"),
                        div_resp.hovered() || self.resizing_split,
                    );
                    if div_ht > 0.01 {
                        ui.painter().line_segment(
                            [
                                egui::pos2(div_rect.center().x, div_rect.min.y + 12.0),
                                egui::pos2(div_rect.center().x, div_rect.max.y - 12.0),
                            ],
                            egui::Stroke::new(1.0_f32, p.accent.gamma_multiply(div_ht * 0.30)),
                        );
                    }
                    let grab_h = 38.0 + 18.0 * div_ht;
                    let grab_rect =
                        egui::Rect::from_center_size(div_rect.center(), egui::vec2(5.0, grab_h));
                    let grab_col = lerp_color(
                        lerp_color(p.border, p.ink_muted, 0.25),
                        p.accent,
                        div_ht,
                    );
                    ui.painter().rect_filled(grab_rect, 2.5, grab_col);
                    if self.resizing_split {
                        let pct_l = (ratio * 100.0).round() as i32;
                        let pct_r = 100 - pct_l;
                        let badge = egui::Rect::from_center_size(
                            egui::pos2(div_rect.center().x, div_rect.min.y + 48.0),
                            egui::vec2(76.0, 24.0),
                        );
                        paint_elevated_pill(
                            ui.painter(),
                            badge,
                            12.0,
                            p.surface_elevated,
                            p.accent,
                            0.65,
                        );
                        ui.painter().text(
                            badge.center(),
                            egui::Align2::CENTER_CENTER,
                            format!("{pct_l}% / {pct_r}%"),
                            egui::FontId::proportional(11.0),
                            p.ink,
                        );
                    }

                    if let Some(sid) = sec_id {
                        ui.painter().rect_filled(right_outer, 10.0, p.canvas);
                        let right_header = egui::Rect::from_min_size(
                            egui::pos2(right_outer.min.x + 1.0, right_outer.min.y + 1.0),
                            egui::vec2((right_w - 2.0).max(40.0), header_h),
                        );
                        self.draw_pane_header(
                            ui,
                            p,
                            right_header,
                            sid,
                            PaneFocus::Secondary,
                            false,
                            &mut do_swap,
                            &mut close_pane,
                        );
                        let right_body = egui::Rect::from_min_size(
                            egui::pos2(right_outer.min.x + 1.0, right_header.max.y),
                            egui::vec2(
                                (right_w - 2.0).max(40.0),
                                (avail.height() - header_h - 2.0).max(40.0),
                            ),
                        );
                        ui.painter().rect_filled(right_body, 0.0, p.canvas);
                        self.render_pane(
                            ui,
                            frame,
                            p,
                            ppp,
                            sid,
                            right_body,
                            right_focused,
                            &mut visible_panes,
                            &mut retry_tab,
                            &mut home_tab,
                        );
                        ui.painter().rect_stroke(
                            right_outer,
                            10.0,
                            egui::Stroke::new(
                                if right_focused { 1.25_f32 } else { 1.0_f32 },
                                if right_focused {
                                    lerp_color(p.border, p.accent, 0.45)
                                } else {
                                    p.border
                                },
                            ),
                            egui::StrokeKind::Inside,
                        );
                    }

                    if do_swap {
                        self.swap_split_panes();
                    }
                    if let Some(closed) = close_pane {
                        let survivor = if closed == PaneFocus::Primary {
                            sec_id.unwrap_or(primary_id)
                        } else {
                            primary_id
                        };
                        self.unlink_split_pair(survivor);
                    }
                } else {
                    ui.painter().rect_stroke(
                        avail,
                        10.0,
                        egui::Stroke::new(1.0_f32, p.border),
                        egui::StrokeKind::Inside,
                    );
                    let inner = avail.shrink(1.0);
                    ui.painter().rect_filled(inner, 0.0, p.canvas);
                    self.render_pane(
                        ui,
                        frame,
                        p,
                        ppp,
                        self.state.active_tab_id,
                        inner,
                        true,
                        &mut visible_panes,
                        &mut retry_tab,
                        &mut home_tab,
                    );
                }
            });

        // Floating `...` Popover Menu (expanded sidebar)
        self.render_more_menu_area(ctx, p, frame, focused_id);

        // Floating transparent popover for collapsed rail '...' button
        if self.rail_more_open {
            self.render_rail_more_viewport(ctx, p, frame, focused_id);
        }

        // Transparent floating split-drop overlay + webpage blur when dragging a tab
        let dragging_active = self.dragging_tab.as_ref().is_some_and(|d| d.active);
        if dragging_active {
            self.set_drag_blur(Some(self.state.active_tab_id));
            self.render_split_drop_overlay(ctx, p, frame, any_down);
        } else {
            self.set_drag_blur(None);
        }

        // Floating opaque top-center search bar with History & Live Suggestions
        self.render_top_search_viewport(
            ctx,
            p,
            frame,
            focused_id,
            &current_url,
            content_left,
            content_right,
            content_w,
            in_top_center_zone,
        );

        // Floating opaque suggestions dropdown for the sidebar address bar
        self.render_sidebar_suggestions_viewport(ctx, p, frame, focused_id, sidebar_visible);

        // Safari / Arc-style History Popover viewport
        if self.history_popover_open {
            self.render_history_popover_viewport(
                ctx,
                p,
                frame,
                focused_id,
                sidebar_visible,
                sidebar_w,
            );
        }

        // Downloads Popover viewport
        if self.downloads_popover_open {
            self.render_downloads_popover_viewport(ctx, p, frame, sidebar_visible, sidebar_w);
        }

        // Plugins Popover viewport
        if self.plugins_popover_open {
            self.render_plugins_popover_viewport(
                ctx,
                p,
                frame,
                focused_id,
                sidebar_visible,
                sidebar_w,
            );
        }

        // Active-tab click custom action menu viewport
        self.render_tab_action_menu_viewport(ctx, p, frame, sidebar_visible, sidebar_w);

        // Ctrl+Space Universal / Contextual Active-Site Search Launcher (keeps animating on close)
        self.render_quick_search_viewport(ctx, p, frame, focused_id, &current_url);

        // Webpage right-click context menu viewport
        self.render_context_menu_viewport(ctx, p, frame);

        // Floating Download Notification Bar (bottom-right of webpage viewport)
        self.render_download_toast_viewport(ctx, p, frame);

        // Floating sleek pill Notice Toast (top-right of webpage viewport)
        self.render_notice_toast_viewport(ctx, p, frame);

        self.refresh_tab_ram_estimates();

        // Floating Hover/Collapsed Rail Vane Acoustics popover (auto-closes on outside click)
        if self.acoustics_popover_open && !self.settings_window_open {
            self.render_acoustics_popover_viewport(ctx, p, frame);
        }

        // Floating uBlock Origin Lite / Vane Shield popover (4-step slider, zapper, custom filter, dashboard gear)
        if self.shield_popover_open && !self.settings_window_open {
            self.render_shield_popover_viewport(ctx, p, frame, focused_id);
        }

        // Unclipped floating hover preview card for collapsed rail tabs & icons
        self.render_hover_preview_viewport(ctx, p, frame, current_rail_w);

        // Right-click context menu for hover address bar suggestions
        self.render_suggest_context_menu_viewport(ctx, p, frame, focused_id);

        // Floating Dynamic Island AI Pill (ONLY when hovered/open inside focused Vane!)
        if self.state.enable_vane_ai {
            self.render_ai_island_viewport(ctx, p, frame, focused_id);
        }

        // Floating Vane Picture-in-Picture (PiP) viewport for CEF OSR video tabs
        if self.pip_tab_id.is_some() {
            self.render_pip_viewport(ctx, p, frame);
        }

        // True Android-style Circle to Search lasso overlay
        self.render_circle_to_search_viewport(ctx, p, frame);

        // QR Code preview popup (from right-click "Create QR Code")
        self.render_qr_popup_viewport(ctx, p, frame);

        // Proper Chrome/Edge/Safari-grade dedicated Settings Window
        if self.settings_window_open {
            self.render_settings_window_viewport(ctx, p, frame, focused_id);
        }

        // Foreground: subtle expanding top-center handle + crisp outer window border + drag ghost pill
        let fg_painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("vane_fg_overlays"),
        ));

        if !self.top_bar_open && !self.quick_search_open {
            let handle_t = motion::hover_t(ctx, egui::Id::new("top_handle_anim"), in_top_center_zone);
            let cx = (content_left + content_right) * 0.5;
            let hw = 48.0 + handle_t * 28.0;
            let handle = egui::Rect::from_center_size(
                egui::pos2(cx, screen.min.y + 4.5),
                egui::vec2(hw, 3.2),
            );
            fg_painter.rect_filled(handle, 2.0, lerp_color(p.handle_col, p.accent, handle_t));
        }
        if self.state.enable_vane_ai
            && !self.ai_bar_open
            && !self.ai_island_open
            && is_root_focused
            && !is_minimized
        {
            let ai_t = motion::hover_t(ctx, egui::Id::new("ai_handle_anim"), in_top_right_ai_zone);
            let ah = egui::Rect::from_min_size(
                egui::pos2(screen.max.x - 62.0 - ai_t * 16.0, screen.min.y + 3.0),
                egui::vec2(50.0 + ai_t * 16.0, 4.2),
            );
            fg_painter.rect_filled(ah, 2.2, lerp_color(p.handle_col, p.accent, 0.35 + ai_t * 0.65));
            if primary_pressed && hover_pos.is_some_and(|hp| ah.expand(8.0).contains(hp)) {
                self.ai_bar_open = true;
                self.ai_island_open = true;
                self.ai_bar_left_at = None;
            }
        }

        // Bottom-left compact pill showing active webpage loading state
        self.render_loading_status_pill_viewport(ctx, p, frame, focused_id);

        if let Some(drag) = &self.dragging_tab {
            if drag.active {
                if let Some(pos) = hover_pos {
                    let title = self
                        .tab_index(drag.tab_id)
                        .map(|i| self.state.tabs[i].title.clone())
                        .unwrap_or_else(|| "Tab".to_string());
                    let ghost = egui::Rect::from_center_size(
                        pos + egui::vec2(10.0, -6.0),
                        egui::vec2(162.0, 32.0),
                    );
                    paint_elevated_pill(
                        &fg_painter,
                        ghost,
                        10.0,
                        p.surface_active.gamma_multiply(0.96),
                        p.accent,
                        0.9,
                    );
                    let label = if drag.split_drop_side == Some(SplitDropSide::Left) {
                        "Split Left".to_string()
                    } else if drag.split_drop_side == Some(SplitDropSide::Right) {
                        "Split Right".to_string()
                    } else if drag.split_target.is_some() {
                        format!("Split: {}", truncate_chars(&title, 13))
                    } else if drag.pin_hover {
                        format!("Pin: {}", truncate_chars(&title, 15))
                    } else {
                        truncate_chars(&title, 19)
                    };
                    fg_painter.text(
                        egui::pos2(ghost.min.x + 12.0, ghost.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        egui::FontId::proportional(12.0),
                        p.ink,
                    );
                }
            }
        }

        if !is_maximized {
            fg_painter.rect_stroke(
                screen,
                0.0,
                egui::Stroke::new(1.0_f32, p.border),
                egui::StrokeKind::Inside,
            );
        }

        if let Some(tid) = retry_tab {
            self.reload_tab_fresh(tid, frame);
        }
        if let Some(tid) = home_tab {
            self.navigate_tab(tid, "vane://newtab", frame);
        }

        let mut warm_tabs: std::collections::HashSet<u64> =
            visible_panes.iter().map(|(id, _)| *id).collect();
        for (mid, info) in &self.tab_media {
            if info.playing || info.in_pip {
                warm_tabs.insert(*mid);
            }
        }
        for (tid, last) in &self.tab_last_used {
            if last.elapsed() < Duration::from_secs(600) {
                warm_tabs.insert(*tid);
            }
        }
        if let Some(pid) = self.pip_tab_id {
            if !self.visible_cef_tabs.contains(&pid) {
                let meta = self
                    .tab_index(pid)
                    .map(|i| (self.state.tabs[i].url.clone(), self.state.tabs[i].is_private));
                if let (Some((pu, pp)), Some(ref mut cef)) = (meta, self.cef_osr.as_mut()) {
                    cef.ensure_tab(
                        pid,
                        &pu,
                        pp,
                        self.pip_size.x,
                        self.pip_size.y,
                        ctx.pixels_per_point().max(1.0),
                    );
                    self.visible_cef_tabs.push(pid);
                }
            }
        }
        if let Some(ref mut cef) = self.cef_osr {
            cef.sync_visible_tabs(&self.visible_cef_tabs);
        }
        self.engine.sync_panes_smart(
            &visible_panes,
            self.resizing_split || self.resizing_sidebar || self.resizing_ai_panel,
            &warm_tabs,
            self.state.enable_smart_memory,
        );
    }
}

impl VaneApp {
    #[allow(clippy::too_many_arguments)]
    fn draw_sidebar(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        current_url: &str,
        can_back: bool,
        can_fwd: bool,
        is_maximized: bool,
        on_edge: bool,
    ) {
        let inner_w = ui.available_width().max(176.0);
        let (primary_pressed, any_down, pointer_pos) = ctx.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.any_down(),
                i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()),
            )
        });

        // Top row: Back / Forward / Reload / Collapse | drag area | Windows Min/Max/Close
        ui.allocate_ui_with_layout(
            egui::vec2(inner_w, 28.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);

                if draw_nav_icon_btn(ui, NavIcon::Back, can_back, false, p, Some("Back")).clicked()
                {
                    self.go_back(focused_id, frame);
                }
                if draw_nav_icon_btn(ui, NavIcon::Forward, can_fwd, false, p, Some("Forward"))
                    .clicked()
                {
                    self.go_forward(focused_id, frame);
                }
                if draw_nav_icon_btn(ui, NavIcon::Reload, true, false, p, Some("Reload (Ctrl+R)"))
                    .clicked()
                {
                    let data = self.build_internal_data();
                    self.engine.reload(focused_id, current_url, &data);
                }
                if draw_nav_icon_btn(
                    ui,
                    NavIcon::Sidebar,
                    true,
                    false,
                    p,
                    Some("Hide sidebar (Ctrl+S)"),
                )
                .clicked()
                {
                    self.state.sidebar_open = false;
                    self.rail_tabs_hover = false;
                    self.rail_tabs_left_at = None;
                    self.close_transient_overlays();
                    self.persist();
                }

                let win_btns_w = 25.0 * 3.0 + 2.0 * 2.0;
                let drag_w = (ui.available_width() - win_btns_w).max(6.0);
                let (drag_rect, drag_resp) =
                    ui.allocate_exact_size(egui::vec2(drag_w, 28.0), egui::Sense::click_and_drag());
                let dhov = motion::snappy_hover_t(
                    ctx,
                    egui::Id::new("sidebar_top_drag_h"),
                    drag_resp.hovered() || drag_resp.is_pointer_button_down_on(),
                );
                if drag_w >= 26.0 {
                    let dc = drag_rect.center();
                    let gcol = lerp_color(p.border, p.ink_muted, dhov);
                    for dx in [-6.0_f32, 0.0, 6.0] {
                        ui.painter().circle_filled(egui::pos2(dc.x + dx, dc.y), 1.5, gcol);
                    }
                }
                if drag_resp.is_pointer_button_down_on() {
                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                } else if drag_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::Grab);
                }
                let drag_hover_pos = ctx.input(|i| i.pointer.hover_pos());
                let ptr_in_drag = drag_hover_pos.is_some_and(|pt| drag_rect.contains(pt));
                if !on_edge && primary_pressed && (drag_resp.is_pointer_button_down_on() || ptr_in_drag) {
                    focus_native_window(frame);
                    let is_dbl = drag_resp.double_clicked()
                        || self
                            .grip_last_click_at
                            .is_some_and(|t| t.elapsed() <= Duration::from_millis(380));
                    if is_dbl {
                        self.grip_press_origin = None;
                        self.grip_drag_triggered = false;
                        self.grip_last_click_at = None;
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                    } else {
                        self.grip_last_click_at = Some(Instant::now());
                        self.grip_press_origin = drag_hover_pos;
                        self.grip_drag_triggered = false;
                    }
                } else if drag_resp.double_clicked() {
                    self.grip_press_origin = None;
                    self.grip_drag_triggered = false;
                    self.grip_last_click_at = None;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                } else if !on_edge && any_down && !self.grip_drag_triggered {
                    if let (Some(origin), Some(cur)) = (self.grip_press_origin, drag_hover_pos) {
                        if cur.distance(origin) >= 3.5 {
                            self.grip_drag_triggered = true;
                            self.grip_press_origin = None;
                            self.grip_last_click_at = None;
                            self.begin_drag(frame);
                        }
                    }
                }

                if draw_win_caption_btn(ui, WinBtn::Minimize, 25.0, 24.0, p).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                }
                if draw_win_caption_btn(ui, WinBtn::Maximize { is_maximized }, 25.0, 24.0, p)
                    .clicked()
                {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!is_maximized));
                }
                if draw_win_caption_btn(ui, WinBtn::Close, 25.0, 24.0, p).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            },
        );
        ui.add_space(10.0);

        // Liquid Glass Address Bar Pill: Shield + URL Input + History + Star (Private tinted when Incognito!)
        let focused_is_private = self
            .tab_index(focused_id)
            .is_some_and(|i| self.state.tabs[i].is_private);
        let is_bookmarked = self.state.bookmarks.iter().any(|b| b.url == current_url);
        let focus_t = motion::snappy_hover_t(ctx, egui::Id::new("addr_focus_t"), self.omnibox_focused);
        let pill_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(inner_w, 34.0));
        self.sidebar_addr_rect = pill_rect;
        let private_tint = egui::Color32::from_rgb(0x6D, 0x56, 0xD6);
        let pill_border = if focused_is_private {
            lerp_color(private_tint.gamma_multiply(0.55), private_tint, focus_t)
        } else {
            lerp_color(p.border, p.accent, focus_t)
        };
        let pill_fill = if focused_is_private {
            lerp_color(p.surface, private_tint.gamma_multiply(0.16), 0.5 + focus_t * 0.3)
        } else {
            lerp_color(p.surface, p.surface_active, focus_t)
        };
        paint_elevated_pill(
            ui.painter(),
            pill_rect,
            17.0,
            pill_fill,
            pill_border,
            if self.omnibox_focused { 0.48 } else { 0.14 },
        );

        let ublock_idx = self.ublock_extension_index();
        let ublock_on = ublock_idx.is_some_and(|i| self.extensions[i].enabled);
        let shield_active = if ublock_idx.is_some() {
            ublock_on
        } else {
            self.state.shield.enabled
        };

        let mut toggle_shield = false;
        let mut open_history = false;
        let mut toggle_bm = false;

        ui.allocate_ui_with_layout(
            egui::vec2(inner_w, 34.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add_space(7.0);
                ui.spacing_mut().item_spacing.x = 4.0;

                let show_count = ublock_idx.is_none()
                    && self.state.shield.enabled
                    && self.state.total_blocked > 0;
                let shield_w = if show_count { 28.0 } else { 22.0 };
                let (sh_rect, sh_resp) =
                    ui.allocate_exact_size(egui::vec2(shield_w, 22.0), egui::Sense::click());
                let sh_tip = if ublock_idx.is_some() {
                    if ublock_on {
                        "uBlock Origin Lite active (click to pause)".to_string()
                    } else {
                        "uBlock Origin Lite paused (click to enable)".to_string()
                    }
                } else if self.state.shield.enabled {
                    format!("Shield on ({} blocked)", self.state.total_blocked)
                } else {
                    "Shield off (click to enable)".to_string()
                };
                let sh_resp = sh_resp.on_hover_text(sh_tip);
                if sh_resp.hovered() {
                    ui.painter().rect_filled(sh_rect, 6.0, p.surface_hover);
                }
                let icon_c = egui::pos2(sh_rect.min.x + 10.5, sh_rect.center().y);
                draw_shield_icon(ui.painter(), icon_c, shield_active, p);
                if show_count {
                    let count_str = if self.state.total_blocked > 99 {
                        "99".to_string()
                    } else {
                        self.state.total_blocked.to_string()
                    };
                    ui.painter().text(
                        egui::pos2(sh_rect.max.x - 1.0, sh_rect.center().y + 3.5),
                        egui::Align2::RIGHT_CENTER,
                        count_str,
                        egui::FontId::proportional(8.5),
                        p.shield_green,
                    );
                }
                if sh_resp.clicked() {
                    toggle_shield = true;
                }

                let right_icons_w = 54.0_f32;
                let text_w = (ui.available_width() - right_icons_w).max(50.0);
                let resp = ui.add_sized(
                    [text_w, 22.0],
                    egui::TextEdit::singleline(&mut self.url_input)
                        .frame(false)
                        .clip_text(true)
                        .hint_text("Search or enter URL"),
                );
                if resp.gained_focus() || self.select_omnibox_all {
                    select_all_text(ctx, resp.id, &self.url_input);
                    self.select_omnibox_all = false;
                    self.suggest_dismissed = false;
                    self.suggest_selected = None;
                }
                if resp.clicked() || self.focus_omnibox {
                    focus_native_window(frame);
                }
                self.omnibox_focused = resp.has_focus();
                if self.focus_omnibox {
                    resp.request_focus();
                    self.focus_omnibox = false;
                }
                if self.omnibox_focused {
                    let suggestions = self.collect_suggestions(&self.url_input, focused_id);
                    let (down, up, esc) = ui.input(|i| {
                        (
                            i.key_pressed(egui::Key::ArrowDown),
                            i.key_pressed(egui::Key::ArrowUp),
                            i.key_pressed(egui::Key::Escape),
                        )
                    });
                    if esc {
                        self.suggest_dismissed = true;
                        self.suggest_selected = None;
                    } else if down && !suggestions.is_empty() {
                        self.suggest_dismissed = false;
                        self.suggest_selected = Some(match self.suggest_selected {
                            Some(i) => (i + 1) % suggestions.len(),
                            None => 0,
                        });
                    } else if up && !suggestions.is_empty() {
                        self.suggest_dismissed = false;
                        self.suggest_selected = Some(match self.suggest_selected {
                            Some(0) | None => suggestions.len() - 1,
                            Some(i) => i - 1,
                        });
                    }
                }
                if (resp.lost_focus() || resp.has_focus())
                    && ui.input(|i| i.key_pressed(egui::Key::Enter))
                {
                    if let Some(sel) = self.suggest_selected {
                        let suggestions = self.collect_suggestions(&self.url_input, focused_id);
                        if let Some(item) = suggestions.get(sel) {
                            self.execute_suggestion(focused_id, item.action.clone(), frame);
                        } else {
                            let input = self.url_input.clone();
                            self.suggest_dismissed = true;
                            self.navigate_tab(focused_id, &input, frame);
                        }
                    } else {
                        let input = self.url_input.clone();
                        self.suggest_dismissed = true;
                        self.navigate_tab(focused_id, &input, frame);
                    }
                }

                let (hi_rect, hi_resp) =
                    ui.allocate_exact_size(egui::vec2(21.0, 21.0), egui::Sense::click());
                let hi_resp = hi_resp.on_hover_text("History (Ctrl+H)");
                if hi_resp.hovered() || self.history_popover_open {
                    ui.painter().rect_filled(hi_rect, 6.0, p.surface_hover);
                }
                draw_clock_icon(
                    ui.painter(),
                    hi_rect.center(),
                    5.2,
                    if self.history_popover_open {
                        p.accent
                    } else if hi_resp.hovered() {
                        p.ink
                    } else {
                        p.ink_muted
                    },
                );
                if hi_resp.clicked() {
                    open_history = true;
                }

                let (st_rect, st_resp) =
                    ui.allocate_exact_size(egui::vec2(21.0, 21.0), egui::Sense::click());
                let st_resp = st_resp.on_hover_text(if is_bookmarked {
                    "Unpin favorite"
                } else {
                    "Pin to favorites"
                });
                let star_pop =
                    motion::spring_back_t(ctx, st_resp.id.with("star_pop"), is_bookmarked);
                if st_resp.hovered() {
                    ui.painter().rect_filled(st_rect, 6.0, p.surface_hover);
                }
                draw_star_icon(
                    ui.painter(),
                    st_rect.center(),
                    5.4 + star_pop * 0.6,
                    is_bookmarked,
                    if is_bookmarked {
                        p.warning
                    } else if st_resp.hovered() {
                        p.ink
                    } else {
                        p.ink_muted
                    },
                );
                if st_resp.clicked() {
                    toggle_bm = true;
                }
            },
        );

        if toggle_shield {
            self.shield_popover_open = !self.shield_popover_open;
            if self.shield_popover_open {
                self.acoustics_popover_open = false;
                self.shield_opened_at = Some(Instant::now());
                self.shield_was_focused = false;
            }
        }
        if open_history {
            self.toggle_history_popover();
        }
        if toggle_bm {
            self.toggle_bookmark_focused();
        }

        ui.add_space(12.0);

        // Arc-Philosophy Logo-Only Pinned Favorites Grid (4 compact square tiles per row)
        let favorites: Vec<Bookmark> = self.state.bookmarks.iter().take(8).cloned().collect();
        let mut fav_nav: Option<String> = None;
        let mut fav_new_tab: Option<String> = None;
        let mut fav_split: Option<String> = None;
        let mut fav_unpin: Option<String> = None;
        let mut pin_zone_rect = egui::Rect::NOTHING;

        if !favorites.is_empty() || self.dragging_tab.as_ref().is_some_and(|d| d.active) {
            let gap = 7.0_f32;
            let cols = 4usize;
            let tile_w = ((inner_w - gap * (cols as f32 - 1.0)) / cols as f32)
                .floor()
                .max(38.0);
            let tile_h = 40.0_f32;
            let grid_start = ui.cursor().min;

            let drag_pin_hover = self
                .dragging_tab
                .as_ref()
                .is_some_and(|d| d.active && d.pin_hover);
            if favorites.is_empty() {
                let drop_rect =
                    egui::Rect::from_min_size(grid_start, egui::vec2(inner_w, tile_h));
                pin_zone_rect = drop_rect;
                ui.allocate_exact_size(drop_rect.size(), egui::Sense::hover());
                ui.painter().rect_filled(
                    drop_rect,
                    10.0,
                    if drag_pin_hover {
                        p.accent_soft
                    } else {
                        p.surface
                    },
                );
                ui.painter().rect_stroke(
                    drop_rect,
                    10.0,
                    egui::Stroke::new(1.2_f32, if drag_pin_hover { p.accent } else { p.border }),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    drop_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    "Drop tab to pin",
                    egui::FontId::proportional(11.5),
                    if drag_pin_hover {
                        p.accent
                    } else {
                        p.ink_muted
                    },
                );
            } else {
                for chunk in favorites.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        for bm in chunk {
                            let is_current = bm.url == current_url;
                            let (tile_rect, resp) = ui.allocate_exact_size(
                                egui::vec2(tile_w, tile_h),
                                egui::Sense::click(),
                            );
                            pin_zone_rect = if pin_zone_rect == egui::Rect::NOTHING {
                                tile_rect
                            } else {
                                pin_zone_rect.union(tile_rect)
                            };
                            let ht = motion::snappy_hover_t(ctx, resp.id.with("pin_h"), resp.hovered());
                            let lift_rect = tile_rect.translate(egui::vec2(0.0, -ht * 1.4));
                            let fill = if is_current {
                                p.surface_active
                            } else {
                                lerp_color(p.surface, p.surface_hover, ht)
                            };
                            let border = if is_current {
                                p.accent
                            } else {
                                lerp_color(p.border, p.accent.gamma_multiply(0.55), ht)
                            };
                            paint_elevated_pill(
                                ui.painter(),
                                lift_rect,
                                10.0,
                                fill,
                                border,
                                if is_current { 0.35 } else { ht * 0.25 },
                            );

                            paint_real_favicon(
                                ui.painter(),
                                lift_rect.center(),
                                18.0,
                                &bm.url,
                                false,
                                &self.favicon_textures,
                                &self.favicon_loader,
                                &mut self.favicon_requested,
                                p,
                            );

                            if is_current {
                                ui.painter().circle_filled(
                                    egui::pos2(lift_rect.center().x, lift_rect.max.y - 4.0),
                                    1.8,
                                    p.accent,
                                );
                            }

                            let bm_url = bm.url.clone();
                            let resp = resp.on_hover_text(format!("{}\n{}", bm.title, bm.url));
                            if resp.clicked() {
                                fav_nav = Some(bm_url.clone());
                            }
                            if resp.middle_clicked() {
                                fav_new_tab = Some(bm_url.clone());
                            }
                            resp.context_menu(|ui| {
                                if ui.button("Open in New Tab").clicked() {
                                    fav_new_tab = Some(bm_url.clone());
                                    ui.close_menu();
                                }
                                if ui.button("Open in Split View").clicked() {
                                    fav_split = Some(bm_url.clone());
                                    ui.close_menu();
                                }
                                if ui.button("Unpin").clicked() {
                                    fav_unpin = Some(bm_url.clone());
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                    ui.add_space(gap);
                }

                if drag_pin_hover {
                    let ring = pin_zone_rect.expand(3.0);
                    ui.painter().rect_stroke(
                        ring,
                        12.0,
                        egui::Stroke::new(1.5_f32, p.accent),
                        egui::StrokeKind::Outside,
                    );
                }
            }
        }

        if let Some(url) = fav_nav {
            if let Some(existing_id) = self.state.tabs.iter().find(|t| t.url == url).map(|t| t.id) {
                self.switch_to_tab(existing_id);
                self.ensure_tab_loaded(existing_id, frame, self.last_pane_rect);
            } else {
                self.navigate_tab(focused_id, &url, frame);
            }
        }
        if let Some(url) = fav_new_tab {
            let id = self.open_new_tab(&url, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
        if let Some(url) = fav_split {
            let primary = self.state.active_tab_id;
            let sec_id = self.open_new_tab(&url, false);
            self.ensure_tab_loaded(sec_id, frame, self.last_pane_rect);
            self.activate_split_with(primary, sec_id);
        }
        if let Some(url) = fav_unpin {
            self.state.bookmarks.retain(|b| b.url != url);
            self.refresh_open_internal_tabs();
            self.persist();
        }

        ui.add_space(6.0);
        let div_rect = ui.available_rect_before_wrap();
        ui.painter().line_segment(
            [
                egui::pos2(div_rect.min.x + 2.0, div_rect.min.y),
                egui::pos2(div_rect.min.x + inner_w - 2.0, div_rect.min.y),
            ],
            egui::Stroke::new(1.0_f32, p.hairline),
        );
        ui.add_space(10.0);

        let ve_tokens = velements::resolve_tokens(
            ctx.screen_rect().size(),
            self.state.velements_density,
        );
        let active_media = if self.state.show_media_pill {
            self.active_media_tab()
        } else {
            None
        };
        let has_active_dl_bar = self
            .state
            .downloads
            .iter()
            .any(|d| d.status == DownloadStatus::InProgress);
        let sb_budget = velements::SidebarLayoutBudget::compute(
            ui.available_height(),
            active_media.is_some(),
            self.state.enable_vane_acoustics,
            has_active_dl_bar,
            ve_tokens,
        );
        let middle_h = sb_budget.middle_scroll_h;

        let mut nav_to: Option<String> = None;
        let mut switch_to: Option<u64> = None;
        let mut close_id: Option<u64> = None;
        let mut open_new = false;
        let mut open_new_private = false;
        let mut folders_changed = false;
        let mut remove_folder: Option<usize> = None;
        let mut add_current_to_folder: Option<usize> = None;
        let mut remove_folder_item: Option<(usize, usize)> = None;
        let mut submit_folder = false;
        let mut tab_rects: Vec<(usize, u64, egui::Rect)> = Vec::new();
        let mut group_header_rects: Vec<(u64, egui::Rect)> = Vec::new();
        let mut drag_started: Option<(u64, egui::Pos2)> = None;
        let mut toggle_group_collapse: Option<u64> = None;
        let mut cycle_group_color: Option<u64> = None;
        let mut new_tab_in_group: Option<u64> = None;
        let mut remove_group_id: Option<u64> = None;
        let mut submit_group = false;

        ui.allocate_ui_with_layout(
            egui::vec2(inner_w, middle_h),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                ui.set_max_height(middle_h);
                egui::ScrollArea::vertical()
                    .id_salt("vane_sidebar_scroll")
                    .max_height(middle_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                ui.set_max_width(inner_w);

                // Compact Folders header (always accessible via +)
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Folders")
                            .size(11.0)
                            .strong()
                            .color(p.ink_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (pr, presp) = ui.allocate_exact_size(
                            egui::vec2(20.0, 18.0),
                            egui::Sense::click(),
                        );
                        if presp.hovered() {
                            ui.painter().rect_filled(pr, 5.0, p.surface_hover);
                        }
                        draw_plus_icon(
                            ui.painter(),
                            pr.center(),
                            3.6,
                            if presp.hovered() { p.ink } else { p.ink_muted },
                        );
                        if presp.on_hover_text("New folder").clicked() {
                            self.creating_folder = !self.creating_folder;
                            if self.creating_folder {
                                self.focus_folder_input = true;
                            } else {
                                self.new_folder_name.clear();
                            }
                        }
                    });
                });

                if self.creating_folder {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let fw = (inner_w - 48.0).max(80.0);
                        let fresp = ui.add_sized(
                            [fw, 24.0],
                            egui::TextEdit::singleline(&mut self.new_folder_name)
                                .clip_text(true)
                                .hint_text("Folder name"),
                        );
                        if self.focus_folder_input {
                            fresp.request_focus();
                            self.focus_folder_input = false;
                        }
                        if fresp.clicked() {
                            focus_native_window(frame);
                        }
                        if (fresp.lost_focus() || fresp.has_focus())
                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                        {
                            submit_folder = true;
                        }
                        if ui.small_button("Add").clicked() {
                            submit_folder = true;
                        }
                    });
                }

                if !self.state.folders.is_empty() {
                    ui.add_space(3.0);
                    for (fi, folder) in self.state.folders.iter_mut().enumerate() {
                        let (f_rect, f_resp) =
                            ui.allocate_exact_size(egui::vec2(inner_w, 29.0), egui::Sense::click());
                        let open_t = motion::pop_t(
                            ctx,
                            egui::Id::new(("fld_rot", folder.id)),
                            !folder.collapsed,
                        );
                        let add_rect = egui::Rect::from_center_size(
                            egui::pos2(f_rect.max.x - 34.0, f_rect.center().y),
                            egui::vec2(18.0, 18.0),
                        );
                        let del_rect = egui::Rect::from_center_size(
                            egui::pos2(f_rect.max.x - 14.0, f_rect.center().y),
                            egui::vec2(18.0, 18.0),
                        );
                        let add_resp = ui
                            .interact(
                                add_rect,
                                ui.id().with(("fld_add", folder.id)),
                                egui::Sense::click(),
                            )
                            .on_hover_text("Add active tab");
                        let del_resp = ui
                            .interact(
                                del_rect,
                                ui.id().with(("fld_del", folder.id)),
                                egui::Sense::click(),
                            )
                            .on_hover_text("Delete folder");
                        let show_actions =
                            f_resp.hovered() || add_resp.hovered() || del_resp.hovered();
                        let f_ht = motion::hover_t(ctx, f_resp.id.with("fld_h"), show_actions);
                        if f_ht > 0.01 {
                            ui.painter().rect_filled(
                                f_rect,
                                8.0,
                                lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, f_ht),
                            );
                        }
                        draw_animated_chevron(
                            ui.painter(),
                            egui::pos2(f_rect.min.x + 11.0, f_rect.center().y),
                            open_t,
                            p.ink_muted,
                        );

                        let label_max = ((f_rect.max.x
                            - if show_actions { 52.0 } else { 28.0 }
                            - f_rect.min.x
                            - 24.0)
                            / 6.7)
                            .floor()
                            .max(6.0) as usize;
                        ui.painter().text(
                            egui::pos2(f_rect.min.x + 24.0, f_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&folder.name, label_max),
                            egui::FontId::proportional(12.4),
                            p.ink,
                        );

                        if show_actions {
                            draw_plus_icon(ui.painter(), add_rect.center(), 3.4, p.ink_muted);
                            draw_close_x(ui.painter(), del_rect.center(), 3.0, p.ink_muted);
                        } else {
                            ui.painter().text(
                                egui::pos2(f_rect.max.x - 10.0, f_rect.center().y),
                                egui::Align2::RIGHT_CENTER,
                                folder.items.len().to_string(),
                                egui::FontId::proportional(11.0),
                                p.ink_muted,
                            );
                        }

                        if add_resp.clicked() {
                            add_current_to_folder = Some(fi);
                        } else if del_resp.clicked() {
                            remove_folder = Some(fi);
                        } else if f_resp.clicked() {
                            folder.collapsed = !folder.collapsed;
                            folders_changed = true;
                        }

                        if !folder.collapsed {
                            for (ii, item) in folder.items.iter().enumerate() {
                                let (i_rect, i_resp) = ui.allocate_exact_size(
                                    egui::vec2(inner_w, 26.0),
                                    egui::Sense::click(),
                                );
                                let rm_rect = egui::Rect::from_center_size(
                                    egui::pos2(i_rect.max.x - 14.0, i_rect.center().y),
                                    egui::vec2(18.0, 18.0),
                                );
                                let rm_resp = ui.interact(
                                    rm_rect,
                                    ui.id().with(("fld_item_rm", folder.id, ii)),
                                    egui::Sense::click(),
                                );
                                let item_hov = i_resp.hovered() || rm_resp.hovered();
                                let iht = motion::snappy_hover_t(
                                    ctx,
                                    i_resp.id.with("fld_item_h"),
                                    item_hov,
                                );
                                if iht > 0.01 {
                                    ui.painter().rect_filled(
                                        i_rect,
                                        7.0,
                                        lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, iht),
                                    );
                                }
                                let max_c = ((i_rect.max.x - 30.0 - (i_rect.min.x + 24.0)) / 6.7)
                                    .floor()
                                    .max(6.0) as usize;
                                ui.painter().text(
                                    egui::pos2(i_rect.min.x + 24.0, i_rect.center().y),
                                    egui::Align2::LEFT_CENTER,
                                    truncate_chars(&item.title, max_c),
                                    egui::FontId::proportional(12.0),
                                    p.ink_muted,
                                );
                                if item_hov {
                                    draw_close_x(ui.painter(), rm_rect.center(), 2.8, p.ink_muted);
                                }
                                if rm_resp.clicked() {
                                    remove_folder_item = Some((fi, ii));
                                } else if i_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(&item.url)
                                    .clicked()
                                {
                                    nav_to = Some(item.url.clone());
                                }
                            }
                        }
                    }
                }

                ui.add_space(10.0);

                // Today vertical tabs with Tab Groups, drag-to-reorder, drag-to-group, drag-to-split, and drag-to-pin
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Today")
                            .size(11.0)
                            .strong()
                            .color(p.ink_muted),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (gr, gresp) = ui.allocate_exact_size(
                            egui::vec2(20.0, 18.0),
                            egui::Sense::click(),
                        );
                        if gresp.hovered() {
                            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect_filled(gr, 5.0, p.surface_hover);
                        }
                        draw_group_icon(
                            ui.painter(),
                            gr.center(),
                            if gresp.hovered() || self.creating_group {
                                p.accent
                            } else {
                                p.ink_muted
                            },
                        );
                        if gresp.on_hover_text("New tab group").clicked() {
                            self.creating_group = !self.creating_group;
                            if self.creating_group {
                                self.focus_group_input = true;
                            } else {
                                self.new_group_name.clear();
                            }
                        }
                        ui.add_space(4.0);
                        ui.label(
                            egui::RichText::new(self.state.tabs.len().to_string())
                                .size(11.0)
                                .color(p.ink_muted),
                        );
                    });
                });

                if self.creating_group {
                    ui.add_space(4.0);
                    let gf_rect = egui::Rect::from_min_size(
                        ui.cursor().min,
                        egui::vec2(inner_w, 56.0),
                    );
                    ui.painter().rect_filled(gf_rect, 10.0, p.surface);
                    ui.painter().rect_stroke(
                        gf_rect,
                        10.0,
                        egui::Stroke::new(1.0_f32, p.border),
                        egui::StrokeKind::Inside,
                    );
                    let b = egui::UiBuilder::new().max_rect(gf_rect.shrink(6.0));
                    ui.scope_builder(b, |ui| {
                        ui.horizontal(|ui| {
                            let gw = (ui.available_width() - 48.0).max(70.0);
                            let g_in = ui.add_sized(
                                [gw, 22.0],
                                egui::TextEdit::singleline(&mut self.new_group_name)
                                    .frame(false)
                                    .clip_text(true)
                                    .hint_text("Group name..."),
                            );
                            if self.focus_group_input {
                                g_in.request_focus();
                                self.focus_group_input = false;
                            }
                            if (g_in.lost_focus() || g_in.has_focus())
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))
                            {
                                submit_group = true;
                            }
                            if ui.small_button("Add").clicked() {
                                submit_group = true;
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let dark = self.dark_mode();
                            for c in TabGroupColor::ALL {
                                let (cr, cresp) = ui.allocate_exact_size(
                                    egui::vec2(14.0, 14.0),
                                    egui::Sense::click(),
                                );
                                let col = tab_group_color(c, dark);
                                ui.painter().circle_filled(cr.center(), 5.0, col);
                                if self.new_group_color == c {
                                    ui.painter().circle_stroke(
                                        cr.center(),
                                        6.6,
                                        egui::Stroke::new(1.3_f32, p.ink),
                                    );
                                }
                                if cresp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(c.label())
                                    .clicked()
                                {
                                    self.new_group_color = c;
                                }
                            }
                        });
                    });
                    ui.allocate_exact_size(egui::vec2(inner_w, 56.0), egui::Sense::hover());
                    ui.add_space(4.0);
                }

                ui.add_space(5.0);

                let secondary_id = if self.state.split_view.enabled {
                    self.state.split_view.secondary_tab_id
                } else {
                    None
                };

                let drag_snapshot = self.dragging_tab.clone();
                let dark_now = self.dark_mode();
                let groups_snap: Vec<TabGroup> = self.state.tab_groups.clone();
                let tabs_light: Vec<(u64, String, String, bool, bool, bool, Option<u64>)> = self
                    .state
                    .tabs
                    .iter()
                    .map(|t| {
                        let gid = t
                            .group_id
                            .filter(|id| groups_snap.iter().any(|g| g.id == *id));
                        (
                            t.id,
                            t.title.clone(),
                            t.url.clone(),
                            t.loading,
                            t.suspended,
                            t.is_private,
                            gid,
                        )
                    })
                    .collect();
                let tab_count = tabs_light.len();

                // Build ordered render sequence: each group (header + member tabs), then ungrouped tabs
                let mut render_items: Vec<(usize, u64, String, String, bool, bool, bool, Option<egui::Color32>)> = Vec::new();
                for g in &groups_snap {
                    let gcol = tab_group_color(g.color, dark_now);
                    let member_count = tabs_light.iter().filter(|t| t.6 == Some(g.id)).count();
                    let (g_rect, g_resp) =
                        ui.allocate_exact_size(egui::vec2(inner_w, 29.0), egui::Sense::click());
                    group_header_rects.push((g.id, g_rect));
                    let is_drop_grp = self.drag_group_target == Some(g.id);
                    let dot_r = egui::Rect::from_center_size(
                        egui::pos2(g_rect.min.x + 12.0, g_rect.center().y),
                        egui::vec2(14.0, 14.0),
                    );
                    let dot_resp = ui
                        .interact(
                            dot_r,
                            ui.id().with(("tgrp_dot", g.id)),
                            egui::Sense::click(),
                        )
                        .on_hover_text("Click to change group color");
                    let gadd_r = egui::Rect::from_center_size(
                        egui::pos2(g_rect.max.x - 32.0, g_rect.center().y),
                        egui::vec2(18.0, 18.0),
                    );
                    let gdel_r = egui::Rect::from_center_size(
                        egui::pos2(g_rect.max.x - 13.0, g_rect.center().y),
                        egui::vec2(18.0, 18.0),
                    );
                    let gadd_resp = ui
                        .interact(
                            gadd_r,
                            ui.id().with(("tgrp_add", g.id)),
                            egui::Sense::click(),
                        )
                        .on_hover_text("New tab in group");
                    let gdel_resp = ui
                        .interact(
                            gdel_r,
                            ui.id().with(("tgrp_del", g.id)),
                            egui::Sense::click(),
                        )
                        .on_hover_text("Ungroup tabs");
                    let g_hov = g_resp.hovered()
                        || dot_resp.hovered()
                        || gadd_resp.hovered()
                        || gdel_resp.hovered()
                        || is_drop_grp;
                    let g_ht = motion::snappy_hover_t(ctx, g_resp.id.with("tgrp_h"), g_hov);
                    if is_drop_grp {
                        ui.painter().rect_filled(g_rect, 8.0, gcol.gamma_multiply(0.18));
                        ui.painter().rect_stroke(
                            g_rect,
                            8.0,
                            egui::Stroke::new(1.2_f32, gcol),
                            egui::StrokeKind::Inside,
                        );
                    } else if g_ht > 0.01 {
                        ui.painter().rect_filled(
                            g_rect,
                            8.0,
                            lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, g_ht),
                        );
                    }
                    ui.painter().circle_filled(dot_r.center(), 4.6, gcol);
                    let open_t = motion::pop_t(
                        ctx,
                        egui::Id::new(("tgrp_rot", g.id)),
                        !g.collapsed,
                    );
                    draw_animated_chevron(
                        ui.painter(),
                        egui::pos2(g_rect.min.x + 25.0, g_rect.center().y),
                        open_t,
                        p.ink_muted,
                    );
                    let g_label_max = ((g_rect.max.x
                        - if g_hov { 48.0 } else { 30.0 }
                        - (g_rect.min.x + 36.0))
                        / 6.6)
                        .floor()
                        .max(5.0) as usize;
                    ui.painter().text(
                        egui::pos2(g_rect.min.x + 36.0, g_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        truncate_chars(&g.name, g_label_max),
                        egui::FontId::proportional(12.2),
                        p.ink,
                    );
                    if g_hov && !is_drop_grp {
                        if gadd_resp.hovered() {
                            ui.painter().rect_filled(gadd_r, 5.0, p.surface_active);
                        }
                        if gdel_resp.hovered() {
                            ui.painter().rect_filled(gdel_r, 5.0, p.surface_active);
                        }
                        draw_plus_icon(ui.painter(), gadd_r.center(), 3.2, p.ink_muted);
                        draw_close_x(ui.painter(), gdel_r.center(), 2.9, p.ink_muted);
                    } else {
                        let badge_r = egui::Rect::from_center_size(
                            egui::pos2(g_rect.max.x - 14.0, g_rect.center().y),
                            egui::vec2(18.0, 15.0),
                        );
                        ui.painter()
                            .rect_filled(badge_r, 7.5, gcol.gamma_multiply(0.16));
                        ui.painter().text(
                            badge_r.center(),
                            egui::Align2::CENTER_CENTER,
                            member_count.to_string(),
                            egui::FontId::proportional(10.0),
                            gcol,
                        );
                    }
                    if dot_resp.clicked() {
                        cycle_group_color = Some(g.id);
                    } else if gadd_resp.clicked() {
                        new_tab_in_group = Some(g.id);
                    } else if gdel_resp.clicked() {
                        remove_group_id = Some(g.id);
                    } else if g_resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                    {
                        toggle_group_collapse = Some(g.id);
                    }

                    if !g.collapsed {
                        for (idx, t) in tabs_light.iter().enumerate() {
                            if t.6 == Some(g.id) {
                                render_items.push((
                                    idx,
                                    t.0,
                                    t.1.clone(),
                                    t.2.clone(),
                                    t.3,
                                    t.4,
                                    t.5,
                                    Some(gcol),
                                ));
                            }
                        }
                    }
                    ui.add_space(3.0);
                }
                for (idx, t) in tabs_light.iter().enumerate() {
                    if t.6.is_none() {
                        render_items.push((
                            idx,
                            t.0,
                            t.1.clone(),
                            t.2.clone(),
                            t.3,
                            t.4,
                            t.5,
                            None,
                        ));
                    }
                }

                let mut rendered_split_pair: Option<(u64, u64)> = None;
                for (idx, tid, t_title, t_url, t_loading, t_suspended, t_private, group_col) in
                    &render_items
                {
                    let idx = *idx;
                    let tid = *tid;
                    if let Some((a, b)) = rendered_split_pair {
                        if tid == b && tid != a {
                            continue;
                        }
                    }
                    // Collapse active split-screen pair into one unified side-by-side pill row
                    if self.state.split_view.enabled
                        && tid == self.state.active_tab_id
                    {
                        if let Some(sec_id) = self.state.split_view.secondary_tab_id {
                            if sec_id != tid {
                                if let Some((_, _, s_title, s_url, _, _, s_priv, _)) =
                                    render_items.iter().find(|it| it.1 == sec_id)
                                {
                                    rendered_split_pair = Some((tid, sec_id));
                                    let (pair_r, _) = ui.allocate_exact_size(
                                        egui::vec2(inner_w, 36.0),
                                        egui::Sense::hover(),
                                    );
                                    paint_elevated_pill(
                                        ui.painter(),
                                        pair_r,
                                        11.0,
                                        p.surface_active,
                                        lerp_color(p.border, p.accent, 0.42),
                                        0.35,
                                    );
                                    let mid_x = pair_r.center().x;
                                    let left_r = egui::Rect::from_min_max(
                                        pair_r.min,
                                        egui::pos2(mid_x - 1.0, pair_r.max.y),
                                    );
                                    let right_r = egui::Rect::from_min_max(
                                        egui::pos2(mid_x + 1.0, pair_r.min.y),
                                        pair_r.max,
                                    );
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(mid_x, pair_r.min.y + 7.0),
                                            egui::pos2(mid_x, pair_r.max.y - 7.0),
                                        ],
                                        egui::Stroke::new(1.0_f32, p.border),
                                    );
                                    let left_resp = ui
                                        .interact(left_r, ui.id().with(("split_l", tid)), egui::Sense::click())
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    let right_resp = ui
                                        .interact(right_r, ui.id().with(("split_r", sec_id)), egui::Sense::click())
                                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                                    if focused_id == tid {
                                        ui.painter().rect_filled(left_r.shrink(2.5), 8.5, p.accent_soft);
                                    } else if left_resp.hovered() {
                                        ui.painter().rect_filled(left_r.shrink(2.5), 8.5, p.surface_hover);
                                    }
                                    if focused_id == sec_id {
                                        ui.painter().rect_filled(right_r.shrink(2.5), 8.5, p.accent_soft);
                                    } else if right_resp.hovered() {
                                        ui.painter().rect_filled(right_r.shrink(2.5), 8.5, p.surface_hover);
                                    }
                                    paint_real_favicon(
                                        ui.painter(),
                                        egui::pos2(left_r.min.x + 14.0, left_r.center().y),
                                        14.0,
                                        t_url,
                                        *t_private,
                                        &self.favicon_textures,
                                        &self.favicon_loader,
                                        &mut self.favicon_requested,
                                        p,
                                    );
                                    let max_c = ((left_r.width() - 32.0) / 6.3).floor().max(4.0) as usize;
                                    ui.painter().text(
                                        egui::pos2(left_r.min.x + 25.0, left_r.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(t_title, max_c),
                                        egui::FontId::proportional(11.4),
                                        if focused_id == tid { p.ink } else { p.ink_muted },
                                    );
                                    paint_real_favicon(
                                        ui.painter(),
                                        egui::pos2(right_r.min.x + 13.0, right_r.center().y),
                                        14.0,
                                        s_url,
                                        *s_priv,
                                        &self.favicon_textures,
                                        &self.favicon_loader,
                                        &mut self.favicon_requested,
                                        p,
                                    );
                                    ui.painter().text(
                                        egui::pos2(right_r.min.x + 24.0, right_r.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(s_title, max_c),
                                        egui::FontId::proportional(11.4),
                                        if focused_id == sec_id { p.ink } else { p.ink_muted },
                                    );
                                    if left_resp.clicked() {
                                        switch_to = Some(tid);
                                    } else if right_resp.clicked() {
                                        switch_to = Some(sec_id);
                                    }
                                    if left_resp.secondary_clicked() {
                                        let root_origin = ctx.input(|i| i.viewport().inner_rect).map(|r| r.min).unwrap_or(egui::pos2(120.0, 80.0));
                                        let sw = self.state.sidebar_width.clamp(220.0, 360.0);
                                        self.close_transient_overlays();
                                        self.tab_action_menu = Some((tid, egui::pos2(root_origin.x + sw + 10.0, root_origin.y + pair_r.min.y)));
                                        self.tab_action_opened_at = Some(Instant::now());
                                        self.tab_action_was_focused = false;
                                    } else if right_resp.secondary_clicked() {
                                        let root_origin = ctx.input(|i| i.viewport().inner_rect).map(|r| r.min).unwrap_or(egui::pos2(120.0, 80.0));
                                        let sw = self.state.sidebar_width.clamp(220.0, 360.0);
                                        self.close_transient_overlays();
                                        self.tab_action_menu = Some((sec_id, egui::pos2(root_origin.x + sw + 10.0, root_origin.y + pair_r.min.y)));
                                        self.tab_action_opened_at = Some(Instant::now());
                                        self.tab_action_was_focused = false;
                                    }
                                    ui.add_space(3.0);
                                    continue;
                                }
                            }
                        }
                    }
                    let is_focused = tid == focused_id;
                    let is_secondary = secondary_id == Some(tid);
                    let is_dragged = drag_snapshot
                        .as_ref()
                        .is_some_and(|d| d.active && d.tab_id == tid);
                    let is_split_drop = drag_snapshot
                        .as_ref()
                        .is_some_and(|d| d.active && d.split_target == Some(tid));

                    let (full_row_rect, row_resp) = ui.allocate_exact_size(
                        egui::vec2(inner_w, 34.0),
                        egui::Sense::click_and_drag(),
                    );
                    let row_rect = if let Some(gcol) = group_col {
                        ui.painter().line_segment(
                            [
                                egui::pos2(full_row_rect.min.x + 8.0, full_row_rect.min.y + 3.0),
                                egui::pos2(full_row_rect.min.x + 8.0, full_row_rect.max.y - 3.0),
                            ],
                            egui::Stroke::new(2.2_f32, gcol.gamma_multiply(0.75)),
                        );
                        egui::Rect::from_min_max(
                            egui::pos2(full_row_rect.min.x + 14.0, full_row_rect.min.y),
                            full_row_rect.max,
                        )
                    } else {
                        full_row_rect
                    };
                    tab_rects.push((idx, tid, row_rect));

                    let close_rect = egui::Rect::from_center_size(
                        egui::pos2(row_rect.max.x - 14.0, row_rect.center().y),
                        egui::vec2(20.0, 20.0),
                    );
                    let close_resp = ui
                        .interact(
                            close_rect,
                            ui.id().with(("tab_close", tid)),
                            egui::Sense::click(),
                        )
                        .on_hover_text("Close tab (Ctrl+W)");
                    let row_or_close_hov = row_resp.hovered() || close_resp.hovered();
                    if row_resp.hovered() && !close_resp.hovered() && !self.resizing_sidebar && !is_focused {
                        self.hover_preview = Some(HoverPreview {
                            title: t_title.clone(),
                            subtitle: host_short(t_url),
                            anchor_y: row_rect.min.y,
                            badge: if *t_private {
                                Some("Private")
                            } else if is_focused {
                                Some("Active")
                            } else {
                                None
                            },
                            tab_id: Some(tid),
                            url: t_url.clone(),
                        });
                    }
                    let ht = motion::snappy_hover_t(
                        ctx,
                        row_resp.id.with("tab_h"),
                        row_or_close_hov || is_focused,
                    );

                    if is_split_drop {
                        paint_elevated_pill(
                            ui.painter(),
                            row_rect,
                            10.0,
                            p.accent_soft,
                            p.accent,
                            0.4,
                        );
                    } else if is_focused {
                        paint_elevated_pill(
                            ui.painter(),
                            row_rect,
                            10.0,
                            p.surface_active,
                            p.border,
                            0.35,
                        );
                    } else if ht > 0.01 {
                        ui.painter().rect_filled(
                            row_rect,
                            10.0,
                            lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, ht),
                        );
                    } else if is_secondary {
                        ui.painter().rect_stroke(
                            row_rect,
                            10.0,
                            egui::Stroke::new(1.0_f32, p.border),
                            egui::StrokeKind::Inside,
                        );
                    }

                    let alpha = if is_dragged { 0.42 } else { 1.0 };
                    let mut text_x = row_rect.min.x + 11.0;
                    if *t_suspended {
                        ui.painter().text(
                            egui::pos2(text_x, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            "z",
                            egui::FontId::proportional(10.5),
                            p.ink_muted.gamma_multiply(alpha),
                        );
                        text_x += 14.0;
                    } else if *t_loading
                        && !is_vane_url(t_url)
                        && !t_url.starts_with("chrome-extension://")
                    {
                        ui.painter().circle_filled(
                            egui::pos2(text_x + 4.0, row_rect.center().y),
                            3.0,
                            p.accent.gamma_multiply(alpha),
                        );
                        text_x += 14.0;
                    } else {
                        paint_real_favicon(
                            ui.painter(),
                            egui::pos2(text_x + 7.5, row_rect.center().y),
                            15.5,
                            t_url,
                            *t_private,
                            &self.favicon_textures,
                            &self.favicon_loader,
                            &mut self.favicon_requested,
                            p,
                        );
                        text_x += 22.0;
                    }

                    let show_close = (is_focused || row_or_close_hov) && !is_split_drop;
                    let ram_label: Option<String> = if is_split_drop || is_secondary || show_close || *t_private {
                        None
                    } else if let Some(tab_ref) = self.state.tabs.iter().find(|t| t.id == tid) {
                        if tab_ref.suspended {
                            Some("Sleep".to_string())
                        } else if !is_vane_url(t_url) {
                            self.tab_ram_mb
                                .get(&tid)
                                .copied()
                                .filter(|&m| m >= 1.0)
                                .map(|m| format!("{m:.0}M"))
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    let right_pad = if is_split_drop || is_secondary {
                        48.0
                    } else if *t_private && !show_close {
                        52.0
                    } else if ram_label.is_some() {
                        42.0
                    } else {
                        28.0
                    };
                    let avail_chars =
                        ((row_rect.max.x - right_pad - text_x) / 6.7).floor().max(6.0) as usize;
                    ui.painter().text(
                        egui::pos2(text_x, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        truncate_chars(t_title, avail_chars),
                        egui::FontId::proportional(12.5),
                        lerp_color(p.ink_muted, p.ink, ht).gamma_multiply(alpha),
                    );

                    if let Some(rl) = ram_label {
                        let is_sleep = rl == "Sleep";
                        let b_rect = egui::Rect::from_center_size(
                            egui::pos2(row_rect.max.x - 21.0, row_rect.center().y),
                            egui::vec2(32.0, 15.0),
                        );
                        ui.painter().rect_filled(
                            b_rect,
                            7.5,
                            if is_sleep { p.accent_soft } else { p.surface_hover.gamma_multiply(0.85) },
                        );
                        ui.painter().text(
                            b_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            rl,
                            egui::FontId::monospace(8.6),
                            if is_sleep { p.accent } else { p.ink_muted },
                        );
                    }

                    if *t_private && !is_split_drop && !show_close {
                        ui.painter().text(
                            egui::pos2(row_rect.max.x - 10.0, row_rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            "Private",
                            egui::FontId::proportional(10.0),
                            p.accent,
                        );
                    }

                    if is_split_drop {
                        let badge_rect = egui::Rect::from_center_size(
                            egui::pos2(row_rect.max.x - 24.0, row_rect.center().y),
                            egui::vec2(38.0, 18.0),
                        );
                        ui.painter().rect_filled(badge_rect, 6.0, p.accent);
                        ui.painter().text(
                            badge_rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Split",
                            egui::FontId::proportional(10.0),
                            p.accent_on,
                        );
                    } else if is_secondary {
                        ui.painter().text(
                            egui::pos2(close_rect.min.x - 6.0, row_rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            "R",
                            egui::FontId::proportional(10.0),
                            p.accent,
                        );
                    }

                    if close_resp.hovered() {
                        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if show_close {
                        if close_resp.hovered() {
                            ui.painter().rect_filled(close_rect, 5.0, p.surface_hover);
                        }
                        draw_close_x(
                            ui.painter(),
                            close_rect.center(),
                            3.2,
                            if close_resp.hovered() {
                                p.ink
                            } else {
                                p.ink_muted
                            },
                        );
                    }

                    if let Some(d) = &drag_snapshot {
                        if d.active && d.split_target.is_none() && d.split_drop_side.is_none() {
                            if d.insert_index == Some(idx) {
                                let y = row_rect.min.y - 1.5;
                                ui.painter().line_segment(
                                    [
                                        egui::pos2(row_rect.min.x + 6.0, y),
                                        egui::pos2(row_rect.max.x - 6.0, y),
                                    ],
                                    egui::Stroke::new(2.0_f32, p.accent),
                                );
                                ui.painter().circle_filled(
                                    egui::pos2(row_rect.min.x + 6.0, y),
                                    3.0,
                                    p.accent,
                                );
                            } else if idx + 1 == tab_count
                                && d.insert_index == Some(tab_count)
                            {
                                let y = row_rect.max.y + 1.5;
                                ui.painter().line_segment(
                                    [
                                        egui::pos2(row_rect.min.x + 6.0, y),
                                        egui::pos2(row_rect.max.x - 6.0, y),
                                    ],
                                    egui::Stroke::new(2.0_f32, p.accent),
                                );
                                ui.painter().circle_filled(
                                    egui::pos2(row_rect.min.x + 6.0, y),
                                    3.0,
                                    p.accent,
                                );
                            }
                        }
                    }

                    let row_resp = row_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                    if row_resp.drag_started() && !close_resp.is_pointer_button_down_on() {
                        if let Some(pos) = pointer_pos {
                            drag_started = Some((tid, pos));
                        }
                    } else if close_resp.clicked() {
                        close_id = Some(tid);
                    } else if row_resp.secondary_clicked() {
                        let root_origin = ctx
                            .input(|i| i.viewport().inner_rect)
                            .map(|r| r.min)
                            .unwrap_or(egui::pos2(120.0, 80.0));
                        let sw = self.state.sidebar_width.clamp(220.0, 360.0);
                        let pos = egui::pos2(
                            root_origin.x + sw + 10.0,
                            root_origin.y + row_rect.min.y,
                        );
                        self.close_transient_overlays();
                        self.tab_action_menu = Some((tid, pos));
                        self.tab_action_opened_at = Some(Instant::now());
                        self.tab_action_was_focused = false;
                    } else if row_resp.clicked() {
                        if tid != focused_id {
                            switch_to = Some(tid);
                        }
                    }

                    ui.add_space(3.0);
                }

                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let new_w = (inner_w - 36.0).max(80.0);
                    let (new_rect, new_resp) =
                        ui.allocate_exact_size(egui::vec2(new_w, 32.0), egui::Sense::click());
                    let nt = motion::snappy_hover_t(
                        ctx,
                        new_resp.id.with("new_tab_h"),
                        new_resp.hovered(),
                    );
                    if nt > 0.01 {
                        ui.painter().rect_filled(
                            new_rect,
                            10.0,
                            lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, nt),
                        );
                    }
                    let nt_col = lerp_color(p.ink_muted, p.ink, nt);
                    draw_plus_icon(
                        ui.painter(),
                        egui::pos2(new_rect.min.x + 15.0, new_rect.center().y),
                        4.0,
                        nt_col,
                    );
                    ui.painter().text(
                        egui::pos2(new_rect.min.x + 27.0, new_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        "New Tab",
                        egui::FontId::proportional(12.3),
                        nt_col,
                    );
                    if new_resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("New tab (Ctrl+T)")
                        .clicked()
                    {
                        open_new = true;
                    }

                    let (pr_rect, pr_resp) =
                        ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::click());
                    let pt = motion::snappy_hover_t(
                        ctx,
                        pr_resp.id.with("new_priv_h"),
                        pr_resp.hovered(),
                    );
                    if pt > 0.01 {
                        ui.painter().rect_filled(
                            pr_rect,
                            10.0,
                            lerp_color(egui::Color32::TRANSPARENT, p.surface_hover, pt),
                        );
                    }
                    draw_private_icon(
                        ui.painter(),
                        pr_rect.center(),
                        lerp_color(p.ink_muted, p.accent, pt),
                    );
                    if pr_resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("New Veil Tab (Ctrl+Shift+N)")
                        .clicked()
                    {
                        open_new_private = true;
                    }
                });
            });
            },
        );

        // Begin or update tab drag state for reorder / drag-to-split / drag-to-pin
        if let Some((tab_id, press_pos)) = drag_started {
            self.dragging_tab = Some(TabDragState {
                tab_id,
                press_pos,
                active: false,
                insert_index: None,
                split_target: None,
                split_drop_side: None,
                pin_hover: false,
            });
        }

        if let Some(mut drag) = self.dragging_tab.take() {
            if let Some(pos) = pointer_pos {
                if !drag.active && pos.distance(drag.press_pos) > 5.0 {
                    drag.active = true;
                }
                if drag.active {
                    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                    drag.insert_index = None;
                    drag.split_target = None;
                    drag.split_drop_side = None;
                    self.drag_group_target = None;
                    drag.pin_hover = pin_zone_rect != egui::Rect::NOTHING
                        && pin_zone_rect.expand(4.0).contains(pos);

                    let vp = self.last_viewport_logical_rect;
                    if vp.contains(pos) {
                        drag.split_drop_side = if pos.x < vp.center().x {
                            Some(SplitDropSide::Left)
                        } else {
                            Some(SplitDropSide::Right)
                        };
                    } else if !drag.pin_hover && pos.x <= vp.min.x {
                        for (gid, grect) in &group_header_rects {
                            if grect.contains(pos) {
                                self.drag_group_target = Some(*gid);
                                break;
                            }
                        }
                        if self.drag_group_target.is_none() {
                            for (idx, tid, rect) in &tab_rects {
                                if pos.y >= rect.min.y - 2.0 && pos.y <= rect.max.y + 2.0 {
                                    let rel = ((pos.y - rect.min.y) / rect.height().max(1.0))
                                        .clamp(0.0, 1.0);
                                    if *tid != drag.tab_id && rel > 0.25 && rel < 0.75 {
                                        drag.split_target = Some(*tid);
                                    } else if rel <= 0.5 {
                                        drag.insert_index = Some(*idx);
                                    } else {
                                        drag.insert_index = Some(*idx + 1);
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    ctx.request_repaint();
                }
            }

            if any_down {
                self.dragging_tab = Some(drag);
            } else if drag.active {
                let drop_group = self.drag_group_target.take();
                let prev_active = self.state.active_tab_id;
                if let Some(gid) = drop_group {
                    if let Some(idx) = self.tab_index(drag.tab_id) {
                        self.state.tabs[idx].group_id = Some(gid);
                        self.persist();
                    }
                } else if let Some(side) = drag.split_drop_side {
                    if drag.tab_id != prev_active {
                        match side {
                            SplitDropSide::Left => self.activate_split_with(drag.tab_id, prev_active),
                            SplitDropSide::Right => self.activate_split_with(prev_active, drag.tab_id),
                        }
                        self.ensure_tab_loaded(prev_active, frame, self.last_pane_rect);
                        self.ensure_tab_loaded(drag.tab_id, frame, self.last_pane_rect);
                    }
                } else if let Some(target_id) = drag.split_target {
                    self.activate_split_with(target_id, drag.tab_id);
                    self.ensure_tab_loaded(target_id, frame, self.last_pane_rect);
                    self.ensure_tab_loaded(drag.tab_id, frame, self.last_pane_rect);
                } else if drag.pin_hover {
                    if let Some(idx) = self.tab_index(drag.tab_id) {
                        let title = self.state.tabs[idx].title.clone();
                        let url = self.state.tabs[idx].url.clone();
                        self.pin_url(title, url);
                    }
                } else if let Some(dest) = drag.insert_index {
                    if let Some(from) = self.tab_index(drag.tab_id) {
                        let item = self.state.tabs.remove(from);
                        let target_idx = if dest > from { dest - 1 } else { dest };
                        let clamped = target_idx.min(self.state.tabs.len());
                        self.state.tabs.insert(clamped, item);
                        self.persist();
                    }
                }
            }
        }

        if submit_group {
            let trimmed = self.new_group_name.trim().to_string();
            if !trimmed.is_empty() {
                let gid = self.create_tab_group(trimmed, self.new_group_color);
                if let Some(idx) = self.tab_index(focused_id) {
                    self.state.tabs[idx].group_id = Some(gid);
                    self.persist();
                }
                self.new_group_name.clear();
                self.creating_group = false;
            }
        }
        if let Some(gid) = toggle_group_collapse {
            if let Some(g) = self.state.tab_groups.iter_mut().find(|g| g.id == gid) {
                g.collapsed = !g.collapsed;
                self.persist();
            }
        }
        if let Some(gid) = cycle_group_color {
            if let Some(g) = self.state.tab_groups.iter_mut().find(|g| g.id == gid) {
                g.color = g.color.next();
                self.persist();
            }
        }
        if let Some(gid) = new_tab_in_group {
            let new_id = self.open_new_tab("vane://newtab", true);
            if let Some(idx) = self.tab_index(new_id) {
                self.state.tabs[idx].group_id = Some(gid);
                self.persist();
            }
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }
        if let Some(gid) = remove_group_id {
            self.remove_tab_group(gid);
        }
        if submit_folder {
            self.create_folder();
        }
        if let Some(fi) = add_current_to_folder {
            if let Some(idx) = self.tab_index(focused_id) {
                let bm = Bookmark {
                    title: self.state.tabs[idx].title.clone(),
                    url: self.state.tabs[idx].url.clone(),
                };
                if let Some(folder) = self.state.folders.get_mut(fi) {
                    if !folder.items.iter().any(|x| x.url == bm.url) {
                        folder.items.push(bm);
                        folder.collapsed = false;
                        folders_changed = true;
                    }
                }
            }
        }
        if let Some((fi, ii)) = remove_folder_item {
            if let Some(folder) = self.state.folders.get_mut(fi) {
                if ii < folder.items.len() {
                    folder.items.remove(ii);
                    folders_changed = true;
                }
            }
        }
        if let Some(fi) = remove_folder {
            if fi < self.state.folders.len() {
                self.state.folders.remove(fi);
                folders_changed = true;
            }
        }
        if folders_changed {
            self.persist();
        }
        if let Some(url) = nav_to {
            self.navigate_tab(focused_id, &url, frame);
        }
        if let Some(id) = switch_to {
            self.switch_to_tab(id);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
        if let Some(id) = close_id {
            self.close_tab(id);
        }
        if open_new {
            let new_id = self.open_new_tab("vane://newtab", true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }
        if open_new_private {
            let new_id = self.open_new_tab_with_privacy("vane://newtab", true, true);
            self.ensure_tab_loaded(new_id, frame, self.last_pane_rect);
        }

        // Elevated Apple Music-style bottom Media Player Card
        if let Some((mtab_id, minfo)) = active_media {
            ui.add_space(5.0);
            let card_h = ve_tokens.media_card_h;
            let card_rect = egui::Rect::from_min_size(
                ui.cursor().min,
                egui::vec2(inner_w, card_h),
            );
            ui.allocate_exact_size(egui::vec2(inner_w, card_h), egui::Sense::hover());
            let card_bg = if self.dark_mode() {
                egui::Color32::from_rgb(0x1E, 0x24, 0x33)
            } else {
                egui::Color32::from_rgb(0xF8, 0xFA, 0xFD)
            };
            paint_elevated_pill(
                ui.painter(),
                card_rect,
                14.0,
                card_bg,
                if minfo.playing || minfo.in_pip {
                    lerp_color(p.border, p.accent, 0.45)
                } else {
                    p.border
                },
                0.55,
            );

            let tab_url = self
                .tab_index(mtab_id)
                .map(|i| self.state.tabs[i].url.clone())
                .unwrap_or_default();
            let tab_priv = self
                .tab_index(mtab_id)
                .is_some_and(|i| self.state.tabs[i].is_private);
            let sub = if minfo.in_pip {
                "Picture in Picture".to_string()
            } else if !minfo.artist.trim().is_empty() {
                minfo.artist.clone()
            } else {
                host_short(&tab_url)
            };
            let title_clean = strip_title_badge(&minfo.title);
            let top_cy = card_rect.min.y + 24.0;
            let art_r = egui::Rect::from_center_size(
                egui::pos2(card_rect.min.x + 24.0, top_cy),
                egui::vec2(30.0, 30.0),
            );
            ui.painter().rect_filled(art_r, 8.0, p.accent_soft);
            paint_real_favicon(
                ui.painter(),
                art_r.center(),
                18.0,
                &tab_url,
                tab_priv,
                &self.favicon_textures,
                &self.favicon_loader,
                &mut self.favicon_requested,
                p,
            );
            let jump_rect = egui::Rect::from_min_max(
                egui::pos2(card_rect.min.x + 6.0, card_rect.min.y + 4.0),
                egui::pos2(card_rect.max.x - 10.0, card_rect.min.y + 44.0),
            );
            let jump_resp = ui
                .interact(
                    jump_rect,
                    ui.id().with(("media_jump", mtab_id)),
                    egui::Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Jump to playing tab");
            let text_left = art_r.max.x + 9.0;
            let right_reserve = if minfo.playing { 28.0 } else { 10.0 };
            let text_max = (card_rect.max.x - right_reserve - text_left).max(40.0);
            let max_c = (text_max / 6.5).floor().max(6.0) as usize;
            ui.painter().text(
                egui::pos2(text_left, top_cy - 6.8),
                egui::Align2::LEFT_CENTER,
                truncate_chars(&title_clean, max_c),
                egui::FontId::proportional(11.9),
                p.ink,
            );
            ui.painter().text(
                egui::pos2(text_left, top_cy + 7.5),
                egui::Align2::LEFT_CENTER,
                truncate_chars(&sub, max_c),
                egui::FontId::proportional(10.2),
                if minfo.in_pip { p.accent } else { p.ink_muted },
            );
            if minfo.playing {
                for bi in 0..3 {
                    let bx = card_rect.max.x - 22.0 + (bi as f32) * 5.0;
                    let amp = self.audio_smooth_bands[(bi * 4).min(27)].max(0.24 + (bi as f32) * 0.09);
                    let bh = 12.0 * amp.min(1.0);
                    ui.painter().rect_filled(
                        egui::Rect::from_center_size(
                            egui::pos2(bx, top_cy),
                            egui::vec2(3.0, bh.max(3.5)),
                        ),
                        1.5,
                        p.accent,
                    );
                }
            }
            if jump_resp.clicked() {
                self.switch_to_tab(mtab_id);
                self.ensure_tab_loaded(mtab_id, frame, self.last_pane_rect);
            }

            // Progress seek bar across middle
            let bar_rect = egui::Rect::from_min_max(
                egui::pos2(card_rect.min.x + 12.0, card_rect.min.y + 47.0),
                egui::pos2(card_rect.max.x - 12.0, card_rect.min.y + 50.5),
            );
            let bar_hit = bar_rect.expand2(egui::vec2(0.0, 4.0));
            let bar_resp = ui
                .interact(bar_hit, ui.id().with(("m_seek", mtab_id)), egui::Sense::click())
                .on_hover_cursor(if minfo.duration > 0.0 {
                    egui::CursorIcon::PointingHand
                } else {
                    egui::CursorIcon::Default
                });
            ui.painter().rect_filled(bar_rect, 2.0, p.border);
            let ratio = if minfo.duration > 0.5 {
                (minfo.current_time / minfo.duration).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            if ratio > 0.002 {
                let fill_r = egui::Rect::from_min_max(
                    bar_rect.min,
                    egui::pos2(bar_rect.min.x + bar_rect.width() * ratio, bar_rect.max.y),
                );
                ui.painter().rect_filled(fill_r, 2.0, p.accent);
            }
            if bar_resp.clicked() && minfo.duration > 0.5 {
                if let Some(pos) = bar_resp.interact_pointer_pos() {
                    let r = ((pos.x - bar_rect.min.x) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
                    self.media_seek(mtab_id, r as f64);
                }
            }

            // Bottom transport row with circular accent Play/Pause button
            let ctrl_cy = card_rect.max.y - 17.0;
            let mk_btn = |cx: f32, id_tag: &'static str, tip: &'static str| -> (egui::Rect, egui::Response) {
                let r = egui::Rect::from_center_size(
                    egui::pos2(cx, ctrl_cy),
                    egui::vec2(24.0, 22.0),
                );
                let resp = ui
                    .interact(r, ui.id().with((id_tag, mtab_id)), egui::Sense::click())
                    .on_hover_text(tip)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if resp.hovered() {
                    ui.painter().rect_filled(r, 7.0, p.surface_hover);
                }
                (r, resp)
            };
            let (pip_r, pip_resp) = mk_btn(
                card_rect.min.x + 22.0,
                "m_pip",
                if minfo.in_pip {
                    "Exit Picture-in-Picture (Alt+P)"
                } else {
                    "Picture-in-Picture (Alt+P)"
                },
            );
            if minfo.in_pip {
                ui.painter().rect_filled(pip_r, 7.0, p.accent_soft);
            }
            draw_pip_icon(
                ui.painter(),
                pip_r.center(),
                minfo.in_pip,
                if minfo.in_pip || pip_resp.hovered() { p.accent } else { p.ink_muted },
            );
            if pip_resp.clicked() {
                self.media_toggle_pip(mtab_id);
            }

            let center_x = card_rect.center().x;
            let (prev_r, prev_resp) = mk_btn(center_x - 30.0, "m_prev", "Previous");
            draw_prev_track_icon(
                ui.painter(),
                prev_r.center(),
                if prev_resp.hovered() { p.ink } else { p.ink_muted },
            );
            if prev_resp.clicked() {
                self.media_prev(mtab_id);
            }

            let pp_r = egui::Rect::from_center_size(
                egui::pos2(center_x, ctrl_cy),
                egui::vec2(26.0, 26.0),
            );
            let pp_resp = ui
                .interact(pp_r, ui.id().with(("m_pp", mtab_id)), egui::Sense::click())
                .on_hover_text(if minfo.playing { "Pause" } else { "Play" })
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().circle_filled(
                pp_r.center(),
                13.0,
                if pp_resp.hovered() {
                    lerp_color(p.accent, egui::Color32::WHITE, 0.14)
                } else {
                    p.accent
                },
            );
            if minfo.playing {
                draw_pause_icon(ui.painter(), pp_r.center(), p.accent_on);
            } else {
                draw_play_icon(ui.painter(), pp_r.center(), p.accent_on);
            }
            if pp_resp.clicked() {
                self.media_toggle_play(mtab_id);
            }

            let (next_r, next_resp) = mk_btn(center_x + 30.0, "m_next", "Next");
            draw_next_track_icon(
                ui.painter(),
                next_r.center(),
                if next_resp.hovered() { p.ink } else { p.ink_muted },
            );
            if next_resp.clicked() {
                self.media_next(mtab_id);
            }

            let (vol_r, vol_resp) = mk_btn(
                card_rect.max.x - 22.0,
                "m_vol",
                if minfo.muted { "Unmute" } else { "Mute" },
            );
            draw_volume_icon(
                ui.painter(),
                vol_r.center(),
                minfo.muted,
                if minfo.muted {
                    p.error
                } else if vol_resp.hovered() {
                    p.ink
                } else {
                    p.ink_muted
                },
            );
            if vol_resp.clicked() {
                self.media_toggle_mute(mtab_id);
            }
        }

        // Vane Acoustics (vAudio) slim bar — ALWAYS accessible in normal sidebar mode!
        if self.state.enable_vane_acoustics {
            ui.add_space(4.0);
            let fx_active = self.state.audio_boost_pct > 100
                || self.state.audio_spatial_mode != AudioSpatialMode::Off;
            let fx_label = if fx_active {
                if self.state.audio_spatial_mode != AudioSpatialMode::Off {
                    format!(
                        "Vane Acoustics · {}% · {}",
                        self.state.audio_boost_pct,
                        self.state.audio_spatial_mode.short_label()
                    )
                } else {
                    format!("Vane Acoustics · {}%", self.state.audio_boost_pct)
                }
            } else {
                "Vane Acoustics · vAudio".to_string()
            };
            ui.horizontal(|ui| {
                let (fxr, fx_resp) =
                    ui.allocate_exact_size(egui::vec2(inner_w, ve_tokens.acoustics_bar_h), egui::Sense::click());
                if fx_resp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let fx_t = motion::snappy_hover_t(
                    ctx,
                    egui::Id::new("sb_acoustics_hov"),
                    fx_resp.hovered() || self.acoustics_popover_open,
                );
                let base_bg = if self.acoustics_popover_open || fx_active {
                    p.accent_soft
                } else {
                    p.surface
                };
                ui.painter().rect_filled(
                    fxr,
                    8.0,
                    lerp_color(base_bg, p.surface_hover, fx_t * 0.45),
                );
                draw_acoustics_icon(
                    ui.painter(),
                    egui::pos2(fxr.min.x + 14.0, fxr.center().y),
                    11.0,
                    if fx_active || self.acoustics_popover_open {
                        p.accent
                    } else {
                        p.ink_muted
                    },
                );
                ui.painter().text(
                    egui::pos2(fxr.min.x + 26.0, fxr.center().y),
                    egui::Align2::LEFT_CENTER,
                    fx_label,
                    egui::FontId::proportional(10.8),
                    if fx_active || self.acoustics_popover_open {
                        p.accent
                    } else {
                        p.ink_muted
                    },
                );
                let chev_t = motion::spring_bool(
                    ctx,
                    egui::Id::new("sb_acoustics_chev"),
                    self.acoustics_popover_open,
                    motion::VMotionPreset::Snappy,
                );
                draw_animated_chevron(
                    ui.painter(),
                    egui::pos2(fxr.max.x - 12.0, fxr.center().y),
                    chev_t,
                    p.ink_muted,
                );
                if fx_resp.on_hover_text("Open Vane Acoustics Studio (vAudio)").clicked() {
                    let next = !self.acoustics_popover_open;
                    self.close_transient_overlays();
                    self.acoustics_popover_open = next;
                    if next {
                        self.acoustics_opened_at = Some(Instant::now());
                        self.acoustics_was_focused = false;
                    }
                }
            });
        }

        // Live multi-download progress pill inside expanded sidebar bottom area
        {
            let active_dls: Vec<&DownloadEntry> = self
                .state
                .downloads
                .iter()
                .filter(|d| d.status == DownloadStatus::InProgress)
                .collect();
            if !active_dls.is_empty() {
                ui.add_space(4.0);
                let total_rx: u64 = active_dls.iter().map(|d| d.received_bytes).sum();
                let label = if active_dls.len() == 1 {
                    truncate_chars(&active_dls[0].filename, 20)
                } else {
                    format!("{} files downloading", active_dls.len())
                };
                let (pr, presp) = ui.allocate_exact_size(egui::vec2(inner_w, 36.0), egui::Sense::click());
                if presp.hovered() {
                    ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.painter().rect_filled(pr, 9.0, if presp.hovered() { p.surface_hover } else { p.surface });
                ui.painter().rect_stroke(pr, 9.0, egui::Stroke::new(1.0_f32, p.accent.gamma_multiply(0.45)), egui::StrokeKind::Inside);
                draw_download_icon(ui.painter(), egui::pos2(pr.min.x + 15.0, pr.center().y - 3.0), p.accent);
                ui.painter().text(egui::pos2(pr.min.x + 28.0, pr.min.y + 11.0), egui::Align2::LEFT_CENTER, label, egui::FontId::proportional(11.2), p.ink);
                let sz_txt = if total_rx > 0 { format_bytes(total_rx) } else { "Starting...".to_string() };
                ui.painter().text(egui::pos2(pr.max.x - 10.0, pr.min.y + 11.0), egui::Align2::RIGHT_CENTER, sz_txt, egui::FontId::proportional(10.0), p.accent);
                let track = egui::Rect::from_min_size(egui::pos2(pr.min.x + 28.0, pr.max.y - 10.0), egui::vec2((pr.width() - 38.0).max(40.0), 3.5));
                ui.painter().rect_filled(track, 2.0, p.border);
                let avg = (active_dls.iter().map(|d| if d.total_bytes > 0 { (d.received_bytes as f32 / d.total_bytes as f32).clamp(0.1, 0.98) } else { 0.35 + ((ctx.input(|i| i.time) as f32 * 0.6).sin().abs() * 0.35) }).sum::<f32>() / active_dls.len() as f32).clamp(0.1, 0.98);
                ui.painter().rect_filled(egui::Rect::from_min_size(track.min, egui::vec2(track.width() * avg, track.height())), 2.0, p.accent);
                if presp.on_hover_text("Open Downloads & History").clicked() {
                    self.toggle_downloads_popover();
                }
            }
        }
        // Single-row clean Bottom Sidebar Dock: Pip mascot logo | Split | Downloads | Plugins | ... | Settings Gear
        ui.add_space(4.0);
        let fdiv = ui.available_rect_before_wrap();
        ui.painter().line_segment(
            [
                egui::pos2(fdiv.min.x + 2.0, fdiv.min.y),
                egui::pos2(fdiv.min.x + inner_w - 2.0, fdiv.min.y),
            ],
            egui::Stroke::new(1.0_f32, p.hairline),
        );
        ui.add_space(5.0);

        let has_active_dl = self
            .state
            .downloads
            .iter()
            .any(|d| d.status == DownloadStatus::InProgress);
        ui.allocate_ui_with_layout(
            egui::vec2(inner_w, ve_tokens.dock_row_h),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if draw_vane_logo(ui, 22.0, p)
                    .on_hover_text("Vane New Tab")
                    .clicked()
                {
                    self.open_or_focus_internal_tab("vane://newtab", frame);
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 3.0;
                    if draw_dock_icon_btn(
                        ui,
                        DockIcon::Gear,
                        self.settings_window_open,
                        p,
                        Some("Settings (Ctrl+,)"),
                    )
                    .clicked()
                    {
                        self.toggle_settings_window();
                    }
                    let more_resp = draw_dock_icon_btn(
                        ui,
                        DockIcon::MoreDots,
                        self.more_menu_open,
                        p,
                        Some("More"),
                    );
                    self.more_menu_anchor = Some(more_resp.rect);
                    if more_resp.clicked() {
                        let next = !self.more_menu_open;
                        self.close_transient_overlays();
                        self.more_menu_open = next;
                        if next {
                            self.more_menu_opened_at = Some(Instant::now());
                            self.more_menu_was_focused = false;
                        }
                    }
                    if draw_dock_icon_btn(
                        ui,
                        DockIcon::Plugins,
                        self.plugins_popover_open,
                        p,
                        Some("Plugins (Ctrl+Shift+E)"),
                    )
                    .clicked()
                    {
                        self.toggle_plugins_popover();
                    }
                    let dl_resp = draw_dock_icon_btn(
                        ui,
                        DockIcon::Downloads,
                        self.downloads_popover_open,
                        p,
                        Some("Downloads (Ctrl+J)"),
                    );
                    if has_active_dl {
                        ui.painter().circle_filled(
                            egui::pos2(dl_resp.rect.max.x - 5.0, dl_resp.rect.min.y + 5.0),
                            2.8,
                            p.accent,
                        );
                    }
                    if dl_resp.clicked() {
                        self.toggle_downloads_popover();
                    }
                    if self.state.enable_vane_ai
                        && draw_dock_icon_btn(
                            ui,
                            DockIcon::Ai,
                            self.ai_island_open || self.state.ai_panel_open,
                            p,
                            Some("Vane AI Island & Circle to Search"),
                        )
                        .clicked()
                    {
                        self.ai_island_open = !self.ai_island_open;
                    }
                    if draw_dock_icon_btn(
                        ui,
                        DockIcon::Split,
                        self.state.split_view.enabled,
                        p,
                        Some("Split View (Ctrl+\\)"),
                    )
                    .clicked()
                    {
                        self.more_menu_open = false;
                        self.toggle_split_view();
                    }
                });
            },
        );
    }

    /// Opaque split-drop overlay rendered over the active webpage during tab drag.
    fn render_split_drop_overlay(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        root_any_down: bool,
    ) {
        let vp = self.last_viewport_logical_rect;
        if vp.width() < 200.0 || vp.height() < 160.0 {
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let ov_x = (root_origin.x + vp.min.x).round();
        let ov_y = (root_origin.y + vp.min.y).round();
        let ov_w = vp.width().round();
        let ov_h = vp.height().round();

        let mut overlay_side: Option<SplitDropSide> = self
            .dragging_tab
            .as_ref()
            .and_then(|d| d.split_drop_side);
        let mut overlay_released = false;
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );

        let ov_id = egui::ViewportId::from_hash_of("vane_split_drop_overlay");
        let ov_builder = egui::ViewportBuilder::default()
            .with_title("Vane Split Drop")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(ov_x, ov_y))
            .with_inner_size(egui::vec2(ov_w, ov_h));

        ctx.show_viewport_immediate(ov_id, ov_builder, |ov_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Split Drop", dark, border_rgb);
            let (ov_pos, ov_down) =
                ov_ctx.input(|i| (i.pointer.hover_pos(), i.pointer.any_down()));
            if let Some(pos) = ov_pos {
                overlay_side = if pos.x < ov_w * 0.5 {
                    Some(SplitDropSide::Left)
                } else {
                    Some(SplitDropSide::Right)
                };
            }
            if !ov_down && !root_any_down {
                overlay_released = true;
            }

            let backdrop = p.frame_bg;
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(backdrop))
                .show(ov_ctx, |ui| {
                    let full = ov_ctx.screen_rect();
                    ui.painter().text(
                        egui::pos2(full.center().x, full.min.y + 24.0),
                        egui::Align2::CENTER_CENTER,
                        "Drop onto either half to split view",
                        egui::FontId::proportional(12.5),
                        p.ink_muted,
                    );

                    let pad = 20.0_f32;
                    let top_y = full.min.y + 44.0;
                    let gap = 14.0_f32;
                    let half_w = ((full.width() - pad * 2.0 - gap) * 0.5).max(80.0);
                    let card_h = (full.max.y - pad - top_y).max(80.0);

                    let left_card = egui::Rect::from_min_size(
                        egui::pos2(full.min.x + pad, top_y),
                        egui::vec2(half_w, card_h),
                    );
                    let right_card = egui::Rect::from_min_size(
                        egui::pos2(left_card.max.x + gap, top_y),
                        egui::vec2(half_w, card_h),
                    );

                    for (side, rect, idle_label, active_label) in [
                        (SplitDropSide::Left, left_card, "Split Left", "Drop to Split Left"),
                        (SplitDropSide::Right, right_card, "Split Right", "Drop to Split Right"),
                    ] {
                        let active = overlay_side == Some(side);
                        let t = motion::hover_t(
                            ov_ctx,
                            egui::Id::new(("split_zone_anim", side as u8)),
                            active,
                        );
                        let fill = if dark {
                            lerp_color(p.surface, lerp_color(p.surface, p.accent, 0.16), t)
                        } else {
                            let idle_fill = lerp_color(egui::Color32::WHITE, p.frame_bg, 0.55);
                            let active_fill = lerp_color(egui::Color32::WHITE, p.accent, 0.08);
                            lerp_color(idle_fill, active_fill, t)
                        };
                        let border = lerp_color(p.border, p.accent, t);
                        ui.painter().rect_filled(rect, 12.0, fill);
                        ui.painter().rect_stroke(
                            rect,
                            12.0,
                            egui::Stroke::new(if active { 2.0_f32 } else { 1.0_f32 }, border),
                            egui::StrokeKind::Inside,
                        );

                        let icon_stroke = lerp_color(p.ink_muted, p.accent, t);
                        let icon_fill =
                            lerp_color(p.border, p.accent.gamma_multiply(0.28), t);
                        draw_split_side_icon(
                            ui.painter(),
                            rect.center() - egui::vec2(0.0, 22.0),
                            side == SplitDropSide::Left,
                            icon_stroke,
                            icon_fill,
                        );

                        let label_center = rect.center() + egui::vec2(0.0, 14.0);
                        if active {
                            let badge_rect = egui::Rect::from_center_size(
                                label_center,
                                egui::vec2(164.0, 34.0),
                            );
                            ui.painter().rect_filled(badge_rect, 8.0, p.accent);
                            ui.painter().text(
                                badge_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                active_label,
                                egui::FontId::proportional(13.0),
                                p.accent_on,
                            );
                        } else {
                            ui.painter().text(
                                label_center,
                                egui::Align2::CENTER_CENTER,
                                idle_label,
                                egui::FontId::proportional(13.0),
                                p.ink_muted,
                            );
                        }
                    }
                });
        });

        if let Some(drag) = &mut self.dragging_tab {
            drag.split_drop_side = overlay_side;
        }
        if overlay_released {
            if let Some(drag) = self.dragging_tab.take() {
                if let Some(side) = overlay_side {
                    let prev_active = self.state.active_tab_id;
                    if drag.tab_id != prev_active {
                        match side {
                            SplitDropSide::Left => self.activate_split_with(drag.tab_id, prev_active),
                            SplitDropSide::Right => self.activate_split_with(prev_active, drag.tab_id),
                        }
                        self.ensure_tab_loaded(prev_active, frame, self.last_pane_rect);
                        self.ensure_tab_loaded(drag.tab_id, frame, self.last_pane_rect);
                    }
                }
            }
            self.set_drag_blur(None);
        }
    }

    /// Floating opaque popover menu for the collapsed 40px rail's lower `...` button.
    fn render_rail_more_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let root_h = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.height())
            .unwrap_or(820.0);
        let pop_w = 228.0_f32;
        let pop_h = 398.0_f32;
        let pop_x = (root_origin.x + 48.0).round();
        let pop_y = (root_origin.y + root_h - pop_h - 16.0)
            .max(root_origin.y + 32.0)
            .round();

        let mut close_pop = false;
        let mut open_settings = false;
        let mut open_history = false;
        let mut open_downloads = false;
        let mut open_plugins = false;
        let mut open_inspector = false;
        let mut open_private = false;
        let mut open_devtools = false;
        let mut open_pdf = false;
        let mut toggle_theme = false;
        let mut pick_accent: Option<AccentTheme> = None;
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .popover_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));

        let vp_id = egui::ViewportId::from_hash_of("vane_rail_more_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Menu")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Menu", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.popover_was_focused = true;
            }
            if esc || (self.popover_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let inner = pop_ctx.screen_rect().shrink(10.0);
                    let builder = egui::UiBuilder::new().max_rect(inner);
                    ui.scope_builder(builder, |ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;

                        // Accent swatches row
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(egui::RichText::new("Accent").size(11.0).color(p.ink_muted));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                for accent in AccentTheme::ALL.iter().rev() {
                                    let (sr, sresp) = ui.allocate_exact_size(
                                        egui::vec2(16.0, 16.0),
                                        egui::Sense::click(),
                                    );
                                    ui.painter().circle_filled(
                                        sr.center(),
                                        6.0,
                                        swatch_color(*accent, self.dark_mode()),
                                    );
                                    if *accent == self.state.accent {
                                        ui.painter().circle_stroke(
                                            sr.center(),
                                            7.5,
                                            egui::Stroke::new(1.4_f32, p.ink),
                                        );
                                    }
                                    if sresp.on_hover_text(accent.label()).clicked() {
                                        pick_accent = Some(*accent);
                                    }
                                }
                            });
                        });
                        ui.add_space(4.0);
                        let sep = ui.available_rect_before_wrap();
                        ui.painter().line_segment(
                            [
                                egui::pos2(sep.min.x + 4.0, sep.min.y),
                                egui::pos2(sep.max.x - 4.0, sep.min.y),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );
                        ui.add_space(4.0);

                        let is_dark = self.dark_mode();
                        let draw_item = |ui: &mut egui::Ui, label: &str, kind: u8| -> bool {
                            let (r, resp) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 32.0),
                                egui::Sense::click(),
                            );
                            if resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(r, 8.0, p.surface_hover);
                            }
                            let ic = egui::pos2(r.min.x + 15.0, r.center().y);
                            let col = if resp.hovered() { p.accent } else { p.ink_muted };
                            match kind {
                                0 => draw_settings_icon(ui.painter(), ic, SettingsIcon::General, col),
                                1 => draw_clock_icon(ui.painter(), ic, 5.4, col),
                                2 => draw_download_icon(ui.painter(), ic, col),
                                3 => draw_settings_icon(ui.painter(), ic, SettingsIcon::Extensions, col),
                                4 => draw_theme_icon(ui.painter(), ic, is_dark, col),
                                6 => draw_private_icon(ui.painter(), ic, col),
                                7 => draw_settings_icon(ui.painter(), ic, SettingsIcon::Pdf, col),
                                _ => draw_code_icon(ui.painter(), ic, col),
                            }
                            ui.painter().text(
                                egui::pos2(r.min.x + 32.0, r.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(13.0),
                                p.ink,
                            );
                            resp.clicked()
                        };

                        if draw_item(ui, "New Veil Tab", 6) {
                            open_private = true;
                        }
                        if draw_item(ui, "Settings", 0) {
                            open_settings = true;
                        }
                        if draw_item(ui, "History", 1) {
                            open_history = true;
                        }
                        if draw_item(ui, "Downloads", 2) {
                            open_downloads = true;
                        }
                        if draw_item(ui, "Plugins", 3) {
                            open_plugins = true;
                        }
                        if self.state.pdf_studio_enabled && draw_item(ui, "Vane PDF Studio", 7) {
                            open_pdf = true;
                        }
                        if draw_item(ui, "Vane Notes", 7) {
                            self.rail_more_open = false;
                            self.open_or_focus_internal_tab("vane://notes", frame);
                        }
                        if draw_item(ui, "Runtime Inspector", 5) {
                            open_inspector = true;
                        }
                        if draw_item(ui, if is_dark { "Switch to Light" } else { "Switch to Dark" }, 4) {
                            toggle_theme = true;
                        }
                        if draw_item(ui, "Developer Tools", 5) {
                            open_devtools = true;
                        }
                    });
                });
        });

        if let Some(a) = pick_accent {
            self.set_accent(ctx, a);
        }
        if toggle_theme {
            self.set_theme(
                ctx,
                if self.dark_mode() {
                    ThemeMode::Paper
                } else {
                    ThemeMode::Ink
                },
            );
        }
        if open_private {
            self.rail_more_open = false;
            let id = self.open_new_tab_with_privacy("vane://newtab", true, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        } else if open_settings {
            self.rail_more_open = false;
            self.toggle_settings_window();
        } else if open_history {
            self.rail_more_open = false;
            self.toggle_history_popover();
        } else if open_downloads {
            self.rail_more_open = false;
            self.toggle_downloads_popover();
        } else if open_plugins {
            self.rail_more_open = false;
            self.toggle_plugins_popover();
        } else if open_pdf {
            self.rail_more_open = false;
            self.open_or_focus_internal_tab("vane://pdf", frame);
        } else if open_inspector {
            self.rail_more_open = false;
            self.open_or_focus_internal_tab("vane://inspector", frame);
        } else if open_devtools {
            self.rail_more_open = false;
            self.devtools_open = true;
            self.engine.request_devtools_snapshot(focused_id);
        } else if close_pop {
            self.rail_more_open = false;
        }
        let _ = frame;
    }

    /// Native floating `...` Menu popover anchored cleanly beside the expanded
    /// sidebar (zero overlap with Media Card / Acoustics / footer dock, zero HWND clip).
    fn render_more_menu_area(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        if !self.more_menu_open
            || !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let root_h = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.height())
            .unwrap_or(760.0);
        let pop_w = 232.0_f32;
        let pop_h = 408.0_f32;
        let pop_x = (root_origin.x + self.state.sidebar_width + 8.0).round();
        let pop_y = (root_origin.y + root_h - pop_h - 14.0)
            .max(root_origin.y + 32.0)
            .round();
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];
        let in_grace = self
            .more_menu_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(320));

        let mut close_pop = false;
        let mut pick_accent: Option<AccentTheme> = None;
        let mut act: Option<&'static str> = None;

        let vp_id = egui::ViewportId::from_hash_of("vane_sidebar_more_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Menu")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Menu", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused && !in_grace {
                self.more_menu_was_focused = true;
            }
            if esc || (self.more_menu_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(10)))
                .show(pop_ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;

                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Accent").size(11.0).color(p.ink_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            for accent in AccentTheme::ALL.iter().rev() {
                                let (sr, sresp) = ui.allocate_exact_size(
                                    egui::vec2(16.0, 16.0),
                                    egui::Sense::click(),
                                );
                                ui.painter().circle_filled(
                                    sr.center(),
                                    6.0,
                                    swatch_color(*accent, dark),
                                );
                                if *accent == self.state.accent {
                                    ui.painter().circle_stroke(
                                        sr.center(),
                                        7.5,
                                        egui::Stroke::new(1.5_f32, p.ink),
                                    );
                                }
                                if sresp.on_hover_text(accent.label()).clicked() {
                                    pick_accent = Some(*accent);
                                }
                            }
                        });
                    });
                    ui.add_space(5.0);
                    let sep = ui.available_rect_before_wrap();
                    ui.painter().line_segment(
                        [
                            egui::pos2(sep.min.x + 4.0, sep.min.y),
                            egui::pos2(sep.max.x - 4.0, sep.min.y),
                        ],
                        egui::Stroke::new(1.0_f32, p.hairline),
                    );
                    ui.add_space(5.0);

                    let draw_row = |ui: &mut egui::Ui, label: &str, kind: u8| -> bool {
                        let (r, resp) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 30.0),
                            egui::Sense::click(),
                        );
                        let ht = motion::snappy_hover_t(
                            pop_ctx,
                            egui::Id::new(("more_pop_row", label)),
                            resp.hovered(),
                        );
                        if resp.hovered() {
                            pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if ht > 0.01 {
                            ui.painter().rect_filled(r, 7.0, p.surface_hover.gamma_multiply(ht));
                        }
                        let ic = egui::pos2(r.min.x + 15.0, r.center().y);
                        let col = lerp_color(p.ink_muted, p.accent, ht);
                        match kind {
                            0 => draw_clock_icon(ui.painter(), ic, 5.2, col),
                            1 => draw_download_icon(ui.painter(), ic, col),
                            2 => draw_theme_icon(ui.painter(), ic, dark, col),
                            3 => draw_plus_icon(ui.painter(), ic, 4.0, col),
                            4 => draw_sleep_icon(ui.painter(), ic, col),
                            5 => draw_code_icon(ui.painter(), ic, col),
                            7 => draw_settings_icon(ui.painter(), ic, SettingsIcon::Pdf, col),
                            _ => draw_open_tab_icon(ui.painter(), ic, col),
                        }
                        ui.painter().text(
                            egui::pos2(r.min.x + 31.0, r.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(12.6),
                            p.ink,
                        );
                        resp.clicked()
                    };

                    if draw_row(ui, "History", 0) { act = Some("history"); }
                    if draw_row(ui, "Downloads", 1) { act = Some("downloads"); }
                    if draw_row(ui, if dark { "Switch to Light" } else { "Switch to Dark" }, 2) { act = Some("theme"); }
                    if draw_row(ui, "New Folder", 3) { act = Some("folder"); }
                    if draw_row(ui, "Sleep Idle Tabs", 4) { act = Some("sleep"); }
                    if draw_row(ui, "Auto-Group by Site", 3) { act = Some("autogroup"); }
                    if draw_row(ui, "Vane Notes", 7) { act = Some("notes"); }
                    if self.state.pdf_studio_enabled && draw_row(ui, "Vane PDF Studio", 7) { act = Some("pdf"); }
                    if draw_row(ui, "Runtime Inspector", 5) { act = Some("inspector"); }
                    if draw_row(ui, "Developer Tools", 5) { act = Some("devtools"); }
                    if draw_row(ui, "Open Settings Tab", 6) { act = Some("settings_tab"); }
                });
        });

        if let Some(a) = pick_accent {
            self.set_accent(ctx, a);
        }
        if let Some(kind) = act {
            self.more_menu_open = false;
            self.more_menu_was_focused = false;
            match kind {
                "history" => self.toggle_history_popover(),
                "downloads" => self.toggle_downloads_popover(),
                "theme" => self.set_theme(ctx, if dark { ThemeMode::Paper } else { ThemeMode::Ink }),
                "folder" => {
                    self.creating_folder = true;
                    self.focus_folder_input = true;
                }
                "sleep" => { let _ = self.run_idle_suspension(true); }
                "autogroup" => { let _ = self.auto_group_tabs_by_domain(); }
                "notes" => self.open_or_focus_internal_tab("vane://notes", frame),
                "pdf" => self.open_or_focus_internal_tab("vane://pdf", frame),
                "inspector" => self.open_or_focus_internal_tab("vane://inspector", frame),
                "devtools" => {
                    self.devtools_open = true;
                    self.engine.request_devtools_snapshot(focused_id);
                }
                _ => self.open_or_focus_internal_tab("vane://settings", frame),
            }
        } else if close_pop {
            self.more_menu_open = false;
            self.more_menu_was_focused = false;
        }
    }

    /// Floating opaque top-center search bar with History & Live Suggestions.
    #[allow(clippy::too_many_arguments)]
    fn render_top_search_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        current_url: &str,
        content_left: f32,
        content_right: f32,
        content_w: f32,
        in_top_center_zone: bool,
    ) {
        if !self.top_bar_open
            || !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let show_suggest = !self.suggest_dismissed
            && (self.top_bar_focused
                || self.top_bar_popup_focused
                || self.top_bar_sug_menu.is_some());
        let suggestions = if show_suggest {
            self.collect_suggestions(&self.url_input, focused_id)
        } else {
            Vec::new()
        };
        let row_h = 34.0_f32;
        let bar_h = 42.0_f32;
        let suggest_h = if suggestions.is_empty() {
            0.0
        } else {
            8.0 + (suggestions.len() as f32) * row_h + 6.0
        };
        let pill_w = (content_w - 48.0).min(540.0).max(320.0).round();
        let pill_h = (bar_h + suggest_h).round();
        let popup_w = pill_w;
        let popup_h = pill_h;
        let popup_x =
            (root_origin.x + (content_left + content_right) * 0.5 - popup_w * 0.5).round();
        let popup_y = (root_origin.y + 12.0).max(6.0).round();

        let is_bookmarked = self.state.bookmarks.iter().any(|b| b.url == current_url);
        let ublock_idx = self.ublock_extension_index();
        let ublock_on = ublock_idx.is_some_and(|i| self.extensions[i].enabled);
        let shield_active = if ublock_idx.is_some() {
            ublock_on
        } else {
            self.state.shield.enabled
        };

        let mut submit_top = false;
        let mut chosen_action: Option<(SuggestionAction, SuggestionOpenMode)> = None;
        let mut ctx_req: Option<(SuggestionAction, egui::Pos2)> = None;
        let mut close_top = false;
        let mut toggle_bm = false;
        let mut toggle_shield = false;
        let mut open_history = false;
        let mut popup_hovered = false;
        let mut popup_focused = false;
        let dark = self.dark_mode();
        let border_rgb = if self.top_bar_focused {
            [p.accent.r(), p.accent.g(), p.accent.b()]
        } else {
            theme::border_rgb_with_custom(
                self.state.theme,
                self.state.accent,
                &self.state.custom_accent_hex,
            )
        };

        let popup_id = egui::ViewportId::from_hash_of("vane_floating_search_bar");
        let popup_builder = egui::ViewportBuilder::default()
            .with_title("Vane Search")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(self.focus_top_bar)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(popup_x, popup_y))
            .with_inner_size(egui::vec2(popup_w, popup_h));

        ctx.show_viewport_immediate(popup_id, popup_builder, |popup_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Search", dark, border_rgb);
            let (hov, foc, esc, enter, down, up) = popup_ctx.input(|i| {
                (
                    i.pointer.hover_pos().is_some(),
                    i.focused,
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::ArrowUp),
                )
            });
            popup_hovered = hov;
            popup_focused = foc;
            if esc {
                if !suggestions.is_empty() && !self.suggest_dismissed {
                    self.suggest_dismissed = true;
                    self.suggest_selected = None;
                } else {
                    close_top = true;
                }
            } else if down && !suggestions.is_empty() {
                self.suggest_selected = Some(match self.suggest_selected {
                    Some(i) => (i + 1) % suggestions.len(),
                    None => 0,
                });
            } else if up && !suggestions.is_empty() {
                self.suggest_selected = Some(match self.suggest_selected {
                    Some(0) | None => suggestions.len() - 1,
                    Some(i) => i - 1,
                });
            }

            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(popup_ctx, |ui| {
                    let pill_rect = popup_ctx.screen_rect();
                    let top_row = egui::Rect::from_min_size(
                        egui::pos2(pill_rect.min.x + 12.0, pill_rect.min.y),
                        egui::vec2((pill_rect.width() - 24.0).max(160.0), bar_h),
                    );
                    let builder = egui::UiBuilder::new().max_rect(top_row);
                    ui.scope_builder(builder, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            let (sh_rect, sh_resp) = ui.allocate_exact_size(
                                egui::vec2(28.0, 28.0),
                                egui::Sense::click(),
                            );
                            if sh_resp.hovered() {
                                ui.painter().rect_filled(sh_rect, 14.0, p.surface_hover);
                            }
                            draw_shield_icon(ui.painter(), sh_rect.center(), shield_active, p);
                            if sh_resp.clicked() {
                                toggle_shield = true;
                            }

                            let right_w = 88.0_f32;
                            let text_w = (ui.available_width() - right_w).max(90.0);
                            let resp = ui.add_sized(
                                [text_w, 24.0],
                                egui::TextEdit::singleline(&mut self.url_input)
                                    .frame(false)
                                    .clip_text(true)
                                    .hint_text("Search or enter website"),
                            );
                            if resp.gained_focus() || self.select_top_bar_all {
                                select_all_text(popup_ctx, resp.id, &self.url_input);
                                self.select_top_bar_all = false;
                                self.suggest_dismissed = false;
                                self.suggest_selected = None;
                            }
                            self.top_bar_focused = resp.has_focus();
                            if self.focus_top_bar {
                                resp.request_focus();
                                self.focus_top_bar = false;
                            }
                            if enter && (resp.has_focus() || resp.lost_focus() || popup_focused) {
                                if let Some(sel) = self.suggest_selected {
                                    if let Some(item) = suggestions.get(sel) {
                                        chosen_action =
                                            Some((item.action.clone(), SuggestionOpenMode::CurrentTab));
                                    } else {
                                        submit_top = true;
                                    }
                                } else {
                                    submit_top = true;
                                }
                            }

                            let (hi_rect, hi_resp) = ui.allocate_exact_size(
                                egui::vec2(26.0, 26.0),
                                egui::Sense::click(),
                            );
                            if hi_resp.hovered() {
                                ui.painter().rect_filled(hi_rect, 13.0, p.surface_hover);
                            }
                            draw_clock_icon(
                                ui.painter(),
                                hi_rect.center(),
                                5.5,
                                if hi_resp.hovered() {
                                    p.ink
                                } else {
                                    p.ink_muted
                                },
                            );
                            if hi_resp.clicked() {
                                open_history = true;
                            }

                            let (st_rect, st_resp) = ui.allocate_exact_size(
                                egui::vec2(26.0, 26.0),
                                egui::Sense::click(),
                            );
                            if st_resp.hovered() {
                                ui.painter().rect_filled(st_rect, 13.0, p.surface_hover);
                            }
                            draw_star_icon(
                                ui.painter(),
                                st_rect.center(),
                                5.9,
                                is_bookmarked,
                                if is_bookmarked {
                                    p.warning
                                } else if st_resp.hovered() {
                                    p.ink
                                } else {
                                    p.ink_muted
                                },
                            );
                            if st_resp.clicked() {
                                toggle_bm = true;
                            }

                            let (cl_rect, cl_resp) = ui.allocate_exact_size(
                                egui::vec2(24.0, 24.0),
                                egui::Sense::click(),
                            );
                            if cl_resp.hovered() {
                                ui.painter().rect_filled(cl_rect, 12.0, p.surface_hover);
                            }
                            draw_close_x(
                                ui.painter(),
                                cl_rect.center(),
                                3.4,
                                if cl_resp.hovered() {
                                    p.ink
                                } else {
                                    p.ink_muted
                                },
                            );
                            if cl_resp.clicked() {
                                close_top = true;
                            }
                        });
                    });

                    if !suggestions.is_empty() {
                        ui.painter().line_segment(
                            [
                                egui::pos2(pill_rect.min.x + 14.0, pill_rect.min.y + 42.0),
                                egui::pos2(pill_rect.max.x - 14.0, pill_rect.min.y + 42.0),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );
                        let list_rect = egui::Rect::from_min_max(
                            egui::pos2(pill_rect.min.x + 6.0, pill_rect.min.y + 46.0),
                            egui::pos2(pill_rect.max.x - 6.0, pill_rect.max.y - 6.0),
                        );
                        if let Some((act, mode)) = render_suggestion_rows_ext(
                            ui,
                            popup_ctx,
                            list_rect,
                            &suggestions,
                            self.suggest_selected,
                            p,
                            &mut None,
                            &mut None,
                            Some(&mut ctx_req),
                            egui::pos2(popup_x, popup_y),
                            &self.favicon_textures,
                            &self.favicon_loader,
                            &mut self.favicon_requested,
                        ) {
                            chosen_action = Some((act, mode));
                        }
                    }
                });
        });

        self.top_bar_popup_focused = popup_focused;
        if let Some((act, pos)) = ctx_req {
            self.top_bar_sug_menu = Some((act, pos));
            self.top_bar_sug_menu_opened_at = Some(Instant::now());
            self.top_bar_sug_menu_was_focused = false;
        }
        if toggle_shield {
            self.shield_popover_open = !self.shield_popover_open;
            if self.shield_popover_open {
                self.acoustics_popover_open = false;
                self.shield_opened_at = Some(Instant::now());
                self.shield_was_focused = false;
            }
            close_top = true;
        }
        if open_history {
            self.toggle_history_popover();
            close_top = true;
        }
        if toggle_bm {
            self.toggle_bookmark_focused();
        }
        if let Some((act, mode)) = chosen_action {
            if mode == SuggestionOpenMode::CopyUrl {
                let u = match &act {
                    SuggestionAction::Navigate(u) => u.clone(),
                    SuggestionAction::Search(q) => {
                        normalize_input_url_with_engine(q, self.state.search_engine)
                    }
                    SuggestionAction::SwitchTab(tid) => self
                        .tab_index(*tid)
                        .map(|i| self.state.tabs[i].url.clone())
                        .unwrap_or_default(),
                };
                if !u.is_empty() {
                    ctx.copy_text(u.clone());
                }
            }
            self.execute_suggestion_mode(focused_id, act, mode, frame);
        } else if submit_top {
            let input = self.url_input.clone();
            self.navigate_tab(focused_id, &input, frame);
            self.top_bar_open = false;
            self.top_bar_focused = false;
            self.top_bar_popup_focused = false;
            self.top_bar_left_at = None;
            self.top_bar_opened_at = None;
            self.top_bar_sug_menu = None;
            self.suggest_dismissed = true;
        } else if close_top {
            self.top_bar_open = false;
            self.top_bar_focused = false;
            self.top_bar_popup_focused = false;
            self.top_bar_left_at = None;
            self.top_bar_opened_at = None;
            self.top_bar_sug_menu = None;
            self.suggest_selected = None;
        } else if self.top_bar_open {
            let in_open_grace = self
                .top_bar_opened_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(420));
            let keep_open = self.top_bar_focused
                || popup_focused
                || popup_hovered
                || in_top_center_zone
                || in_open_grace
                || self.top_bar_sug_menu.is_some();
            if keep_open {
                self.top_bar_left_at = None;
                if in_open_grace {
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            } else {
                let started = self.top_bar_left_at.get_or_insert_with(Instant::now);
                if started.elapsed() >= Duration::from_millis(260) {
                    self.top_bar_open = false;
                    self.top_bar_left_at = None;
                    self.top_bar_opened_at = None;
                    ctx.request_repaint();
                } else {
                    ctx.request_repaint_after(Duration::from_millis(120));
                }
            }
        }
    }

    /// Floating opaque suggestions dropdown below the sidebar address bar.
    fn render_sidebar_suggestions_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        sidebar_visible: bool,
    ) {
        if !sidebar_visible
            || !self.omnibox_focused
            || self.suggest_dismissed
            || self.sidebar_addr_rect == egui::Rect::NOTHING
            || !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let suggestions = self.collect_suggestions(&self.url_input, focused_id);
        if suggestions.is_empty() {
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let card_w = self.sidebar_addr_rect.width().max(340.0).round();
        let card_h = (12.0 + (suggestions.len() as f32) * 34.0).round();
        let pop_w = card_w;
        let pop_h = card_h;
        let pop_x = (root_origin.x + self.sidebar_addr_rect.min.x).round();
        let pop_y = (root_origin.y + self.sidebar_addr_rect.max.y + 6.0).round();
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let mut chosen: Option<SuggestionAction> = None;

        let vp_id = egui::ViewportId::from_hash_of("vane_sidebar_suggestions");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Suggestions")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Suggestions", dark, border_rgb);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let list_rect = pop_ctx.screen_rect().shrink(6.0);
                    if let Some(act) = render_suggestion_rows(
                        ui,
                        pop_ctx,
                        list_rect,
                        &suggestions,
                        self.suggest_selected,
                        p,
                        &mut None,
                        &mut None,
                        &self.favicon_textures,
                        &self.favicon_loader,
                        &mut self.favicon_requested,
                    ) {
                        chosen = Some(act);
                    }
                });
        });

        if let Some(act) = chosen {
            self.execute_suggestion(focused_id, act, frame);
        }
    }

    /// Safari / Arc-style rounded History popover with search + Open Full History tab.
    fn render_history_popover_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        sidebar_visible: bool,
        sidebar_w: f32,
    ) {
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let pop_x = (root_origin.x + if sidebar_visible { sidebar_w + 14.0 } else { 48.0 }).round();
        let pop_y = (root_origin.y + 46.0).round();
        let pop_w = 368.0_f32;
        let pop_h = 448.0_f32;

        let mut close_pop = false;
        let mut open_full = false;
        let mut clear_hist = false;
        let mut nav_url: Option<String> = None;
        let mut new_tab_url: Option<String> = None;
        let mut remove_hist: Option<(String, u64)> = None;
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .popover_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));

        let vp_id = egui::ViewportId::from_hash_of("vane_history_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane History")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane History", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.popover_was_focused = true;
            }
            if esc || (self.popover_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let builder = egui::UiBuilder::new().max_rect(pop_ctx.screen_rect().shrink(14.0));
                    ui.scope_builder(builder, |ui| {
                        ui.horizontal(|ui| {
                            draw_clock_icon(
                                ui.painter(),
                                ui.cursor().min + egui::vec2(8.0, 10.0),
                                5.6,
                                p.accent,
                            );
                            ui.add_space(20.0);
                            ui.label(egui::RichText::new("History").size(15.0).strong().color(p.ink));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (cr, cresp) = ui.allocate_exact_size(
                                    egui::vec2(22.0, 22.0),
                                    egui::Sense::click(),
                                );
                                if cresp.hovered() {
                                    ui.painter().rect_filled(cr, 6.0, p.surface_hover);
                                }
                                draw_close_x(
                                    ui.painter(),
                                    cr.center(),
                                    3.6,
                                    if cresp.hovered() {
                                        p.ink
                                    } else {
                                        p.ink_muted
                                    },
                                );
                                if cresp.clicked() {
                                    close_pop = true;
                                }
                            });
                        });
                        ui.add_space(10.0);

                        let srect = egui::Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(ui.available_width(), 32.0),
                        );
                        paint_elevated_pill(ui.painter(), srect, 10.0, p.surface, p.border, 0.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(ui.available_width(), 32.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add_space(10.0);
                                draw_search_icon(
                                    ui.painter(),
                                    ui.cursor().min + egui::vec2(6.0, 16.0),
                                    5.5,
                                    p.ink_muted,
                                );
                                ui.add_space(18.0);
                                let qresp = ui.add_sized(
                                    [ui.available_width() - 8.0, 22.0],
                                    egui::TextEdit::singleline(&mut self.history_query)
                                        .frame(false)
                                        .hint_text("Filter history..."),
                                );
                                if self.focus_history_search {
                                    qresp.request_focus();
                                    self.focus_history_search = false;
                                }
                            },
                        );
                        ui.add_space(10.0);

                        let q = self.history_query.trim().to_ascii_lowercase();
                        let list_h = (ui.available_height() - 40.0).max(80.0);
                        egui::ScrollArea::vertical().max_height(list_h).show(ui, |ui| {
                            let filtered: Vec<&HistoryEntry> = self
                                .state
                                .history
                                .iter()
                                .filter(|h| {
                                    q.is_empty()
                                        || h.title.to_ascii_lowercase().contains(&q)
                                        || h.url.to_ascii_lowercase().contains(&q)
                                })
                                .take(60)
                                .collect();
                            if filtered.is_empty() {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        egui::RichText::new(if q.is_empty() {
                                            "No browsing history yet."
                                        } else {
                                            "No matching visits."
                                        })
                                        .color(p.ink_muted),
                                    );
                                });
                            } else {
                                for entry in filtered {
                                    let (r, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 42.0),
                                        egui::Sense::click(),
                                    );
                                    let rm_r = egui::Rect::from_center_size(
                                        egui::pos2(r.max.x - 14.0, r.center().y),
                                        egui::vec2(20.0, 20.0),
                                    );
                                    let rm_resp = ui.interact(
                                        rm_r,
                                        ui.id().with(("hp_rm", entry.timestamp_secs, &entry.url)),
                                        egui::Sense::click(),
                                    );
                                    let hov = resp.hovered() || rm_resp.hovered();
                                    if hov {
                                        ui.painter().rect_filled(r, 8.0, p.surface_hover);
                                    }
                                    paint_real_favicon(
                                        ui.painter(),
                                        egui::pos2(r.min.x + 18.0, r.center().y),
                                        16.0,
                                        &entry.url,
                                        false,
                                        &self.favicon_textures,
                                        &self.favicon_loader,
                                        &mut self.favicon_requested,
                                        p,
                                    );
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 36.0, r.center().y - 6.5),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(&entry.title, 28),
                                        egui::FontId::proportional(12.5),
                                        p.ink,
                                    );
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 36.0, r.center().y + 7.5),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(&host_short(&entry.url), 24),
                                        egui::FontId::proportional(11.0),
                                        p.ink_muted,
                                    );
                                    if hov {
                                        if rm_resp.hovered() {
                                            ui.painter().rect_filled(rm_r, 5.0, p.surface_active);
                                        }
                                        draw_close_x(
                                            ui.painter(),
                                            rm_r.center(),
                                            3.0,
                                            if rm_resp.hovered() { p.error } else { p.ink_muted },
                                        );
                                    } else {
                                        ui.painter().text(
                                            egui::pos2(r.max.x - 10.0, r.center().y),
                                            egui::Align2::RIGHT_CENTER,
                                            format_relative_time(entry.timestamp_secs),
                                            egui::FontId::proportional(10.5),
                                            p.ink_muted,
                                        );
                                    }
                                    let resp = resp.on_hover_text(&entry.url);
                                    if rm_resp.on_hover_text("Remove from history").clicked() {
                                        remove_hist = Some((entry.url.clone(), entry.timestamp_secs));
                                    } else if resp.clicked() {
                                        nav_url = Some(entry.url.clone());
                                    } else if resp.middle_clicked() {
                                        new_tab_url = Some(entry.url.clone());
                                    }
                                    ui.add_space(2.0);
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button("Open Full History").clicked() {
                                open_full = true;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.state.history.is_empty() && ui.button("Clear").clicked() {
                                    clear_hist = true;
                                }
                            });
                        });
                    });
                });
        });

        if let Some((u, ts)) = remove_hist {
            if let Some(pos) = self
                .state
                .history
                .iter()
                .position(|h| h.url == u && h.timestamp_secs == ts)
            {
                self.state.history.remove(pos);
                self.refresh_open_internal_tabs();
                self.persist();
            }
        }
        if close_pop {
            self.history_popover_open = false;
        }
        if open_full {
            self.history_popover_open = false;
            self.open_or_focus_internal_tab("vane://history", frame);
        }
        if clear_hist {
            self.state.history.clear();
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if let Some(url) = nav_url {
            self.history_popover_open = false;
            self.navigate_tab(focused_id, &url, frame);
        }
        if let Some(url) = new_tab_url {
            self.history_popover_open = false;
            let id = self.open_new_tab(&url, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
    }

    /// Rounded floating Downloads popover (`Ctrl+J`, rail `...`, sidebar `...`).
    fn render_downloads_popover_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        sidebar_visible: bool,
        sidebar_w: f32,
    ) {
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let pop_x = (root_origin.x + if sidebar_visible { sidebar_w + 14.0 } else { 48.0 }).round();
        let pop_y = (root_origin.y + 84.0).round();
        let pop_w = 376.0_f32;
        let pop_h = 418.0_f32;

        let mut close_pop = false;
        let mut open_full = false;
        let mut open_folder = false;
        let mut clear_dl = false;
        let mut open_file_path: Option<String> = None;
        let mut reveal_file_path: Option<String> = None;
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .popover_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));

        let vp_id = egui::ViewportId::from_hash_of("vane_downloads_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Downloads")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Downloads", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.popover_was_focused = true;
            }
            if esc || (self.popover_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let builder = egui::UiBuilder::new().max_rect(pop_ctx.screen_rect().shrink(14.0));
                    ui.scope_builder(builder, |ui| {
                        ui.horizontal(|ui| {
                            draw_download_icon(
                                ui.painter(),
                                ui.cursor().min + egui::vec2(8.0, 10.0),
                                p.accent,
                            );
                            ui.add_space(20.0);
                            ui.label(
                                egui::RichText::new("Downloads")
                                    .size(15.0)
                                    .strong()
                                    .color(p.ink),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (cr, cresp) = ui.allocate_exact_size(
                                    egui::vec2(22.0, 22.0),
                                    egui::Sense::click(),
                                );
                                if cresp.hovered() {
                                    ui.painter().rect_filled(cr, 6.0, p.surface_hover);
                                }
                                draw_close_x(
                                    ui.painter(),
                                    cr.center(),
                                    3.6,
                                    if cresp.hovered() {
                                        p.ink
                                    } else {
                                        p.ink_muted
                                    },
                                );
                                if cresp.clicked() {
                                    close_pop = true;
                                }
                            });
                        });
                        ui.add_space(10.0);

                        let list_h = (ui.available_height() - 40.0).max(80.0);
                        egui::ScrollArea::vertical().max_height(list_h).show(ui, |ui| {
                            if self.state.downloads.is_empty() {
                                ui.add_space(24.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        egui::RichText::new("No downloads yet.").color(p.ink_muted),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(
                                            "Files saved in Vane appear here automatically.",
                                        )
                                        .size(11.5)
                                        .color(p.ink_muted),
                                    );
                                });
                            } else {
                                for d in self.state.downloads.iter().take(40) {
                                    let (r, resp) = ui.allocate_exact_size(
                                        egui::vec2(ui.available_width(), 48.0),
                                        egui::Sense::click(),
                                    );
                                    let folder_r = egui::Rect::from_center_size(
                                        egui::pos2(r.max.x - 32.0, r.center().y),
                                        egui::vec2(48.0, 22.0),
                                    );
                                    let folder_resp = if !d.path.is_empty() {
                                        Some(ui.interact(
                                            folder_r,
                                            ui.id().with(("dl_pop_f", d.id)),
                                            egui::Sense::click(),
                                        ))
                                    } else {
                                        None
                                    };
                                    let is_done =
                                        d.status == DownloadStatus::Completed && !d.path.is_empty();
                                    let hov = resp.hovered()
                                        || folder_resp.as_ref().is_some_and(|fr| fr.hovered());
                                    ui.painter().rect_filled(
                                        r,
                                        9.0,
                                        if hov { p.surface_hover } else { p.surface },
                                    );
                                    let status_col = match d.status {
                                        DownloadStatus::Completed => p.shield_green,
                                        DownloadStatus::Failed => p.error,
                                        DownloadStatus::InProgress => p.accent,
                                    };
                                    draw_download_icon(
                                        ui.painter(),
                                        egui::pos2(r.min.x + 18.0, r.center().y),
                                        status_col,
                                    );
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 36.0, r.center().y - 7.5),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(&d.filename, 26),
                                        egui::FontId::proportional(12.3),
                                        p.ink,
                                    );
                                    let sz = if d.status == DownloadStatus::InProgress && d.received_bytes > 0 {
                                        format_bytes(d.received_bytes)
                                    } else {
                                        format_bytes(d.size_bytes)
                                    };
                                    let sub = if sz.is_empty() {
                                        format!("{} · {}", d.status.label(), host_short(&d.url))
                                    } else {
                                        format!(
                                            "{} · {} · {}",
                                            d.status.label(),
                                            sz,
                                            host_short(&d.url)
                                        )
                                    };
                                    if d.status == DownloadStatus::InProgress {
                                        let tr = egui::Rect::from_min_size(egui::pos2(r.min.x + 36.0, r.max.y - 6.0), egui::vec2((r.width() - 102.0).max(50.0), 3.0));
                                        ui.painter().rect_filled(tr, 1.5, p.border);
                                        let frac = if d.total_bytes > 0 { (d.received_bytes as f32 / d.total_bytes as f32).clamp(0.08, 0.98) } else { 0.42 };
                                        ui.painter().rect_filled(egui::Rect::from_min_size(tr.min, egui::vec2(tr.width() * frac, tr.height())), 1.5, p.accent);
                                    }
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 36.0, r.center().y + 7.5),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(&sub, 34),
                                        egui::FontId::proportional(10.8),
                                        p.ink_muted,
                                    );
                                    if let Some(fr) = folder_resp {
                                        ui.painter().rect_filled(
                                            folder_r,
                                            6.0,
                                            if fr.hovered() {
                                                p.surface_active
                                            } else {
                                                p.surface_elevated
                                            },
                                        );
                                        ui.painter().rect_stroke(
                                            folder_r,
                                            6.0,
                                            egui::Stroke::new(1.0_f32, p.border),
                                            egui::StrokeKind::Inside,
                                        );
                                        ui.painter().text(
                                            folder_r.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "Folder",
                                            egui::FontId::proportional(10.5),
                                            p.ink,
                                        );
                                        if fr.on_hover_text("Show in folder").clicked() {
                                            reveal_file_path = Some(d.path.clone());
                                        }
                                    }
                                    if is_done
                                        && resp
                                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                                            .on_hover_text(&d.path)
                                            .clicked()
                                    {
                                        open_file_path = Some(d.path.clone());
                                    }
                                    ui.add_space(4.0);
                                }
                            }
                        });

                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if widgets::apple_primary_button(ui, pop_ctx, "Download History", p).clicked() {
                                open_full = true;
                            }
                            if widgets::apple_button(ui, pop_ctx, "Folder", p).clicked() {
                                open_folder = true;
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if !self.state.downloads.is_empty() && widgets::vane_chip_button(ui, pop_ctx, "Clear", false, p).clicked()
                                {
                                    clear_dl = true;
                                }
                            });
                        });
                    });
                });
        });

        if let Some(path) = open_file_path {
            open_downloaded_file(&path);
        }
        if let Some(path) = reveal_file_path {
            reveal_in_folder(&path);
        }
        if open_folder {
            let dir = effective_download_dir(&self.state.download_dir);
            open_directory_in_explorer(&dir);
        }
        if close_pop {
            self.downloads_popover_open = false;
        }
        if open_full {
            self.downloads_popover_open = false;
            self.open_or_focus_internal_tab("vane://downloads", frame);
        }
        if clear_dl {
            self.state.downloads.clear();
            self.download_toast = None;
            self.refresh_open_internal_tabs();
            self.persist();
        }
    }

    fn render_plugins_popover_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        sidebar_visible: bool,
        sidebar_w: f32,
    ) {
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let root_h = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.height())
            .unwrap_or(820.0);
        let pop_w = 372.0_f32;
        let pop_h = 444.0_f32;
        let pop_x = (root_origin.x + if sidebar_visible { sidebar_w + 14.0 } else { 48.0 }).round();
        let pop_y = (root_origin.y + root_h - pop_h - 46.0)
            .max(root_origin.y + 32.0)
            .round();

        let mut close_pop = false;
        let mut manage_in_tab = false;
        let mut do_rescan = false;
        let mut do_reload = false;
        let mut do_update_all = false;
        let mut open_webstore = false;
        let mut open_ubol_dash = false;
        let mut dismiss_prog = false;
        let mut toggle_ext_id: Option<String> = None;
        let mut pin_ext_id: Option<String> = None;
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .popover_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));

        // Sort pinned extensions first and apply live search filter
        let q = self.plugins_search.trim().to_ascii_lowercase();
        let mut ordered: Vec<(usize, bool)> = self
            .extensions
            .iter()
            .enumerate()
            .filter(|(_, ext)| {
                q.is_empty()
                    || ext.manifest.name.to_ascii_lowercase().contains(&q)
                    || ext.manifest.description.to_ascii_lowercase().contains(&q)
                    || ext.id.to_ascii_lowercase().contains(&q)
            })
            .map(|(i, ext)| {
                let pinned = self
                    .state
                    .pinned_extension_ids
                    .iter()
                    .any(|pid| pid.eq_ignore_ascii_case(&ext.id));
                (i, pinned)
            })
            .collect();
        ordered.sort_by(|a, b| b.1.cmp(&a.1));
        let active_count = self.extensions.iter().filter(|e| e.enabled).count();

        let vp_id = egui::ViewportId::from_hash_of("vane_plugins_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Extensions")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Extensions", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.popover_was_focused = true;
            }
            if esc || (self.popover_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(14)))
                .show(pop_ctx, |ui| {
                    // Header row: Puzzle icon + title + active pill + Rescan + Close
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(egui::vec2(22.0, 22.0), egui::Sense::hover());
                        ui.painter().rect_filled(ir, 6.0, p.accent_soft);
                        for (ox, oy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                            let sq = egui::Rect::from_center_size(
                                ir.center() + egui::vec2(ox * 3.1, oy * 3.1),
                                egui::vec2(4.4, 4.4),
                            );
                            ui.painter().rect_stroke(sq, 1.2, egui::Stroke::new(1.3_f32, p.accent), egui::StrokeKind::Inside);
                        }
                        ui.label(egui::RichText::new("Extensions").size(14.5).strong().color(p.ink));
                        let badge_txt = format!("{active_count} active");
                        let bp_r = egui::Rect::from_min_size(
                            ui.cursor().min + egui::vec2(2.0, 2.0),
                            egui::vec2(58.0, 18.0),
                        );
                        ui.allocate_exact_size(egui::vec2(62.0, 20.0), egui::Sense::hover());
                        ui.painter().rect_filled(bp_r, 9.0, p.accent_soft);
                        ui.painter().text(
                            bp_r.center(),
                            egui::Align2::CENTER_CENTER,
                            badge_txt,
                            egui::FontId::proportional(10.0),
                            p.accent,
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (cr, cresp) = ui.allocate_exact_size(
                                egui::vec2(24.0, 24.0),
                                egui::Sense::click(),
                            );
                            if cresp.hovered() {
                                ui.painter().rect_filled(cr, 7.0, p.surface_hover);
                            }
                            draw_close_x(
                                ui.painter(),
                                cr.center(),
                                3.6,
                                if cresp.hovered() { p.ink } else { p.ink_muted },
                            );
                            if cresp.clicked() {
                                close_pop = true;
                            }
                            if widgets::vane_chip_button(ui, pop_ctx, "Rescan", false, p).clicked() {
                                do_rescan = true;
                            }
                        });
                    });
                    ui.add_space(8.0);

                    // Rounded search pill
                    let sw = ui.available_width();
                    let (sr, _) = ui.allocate_exact_size(egui::vec2(sw, 32.0), egui::Sense::hover());
                    ui.painter().rect_filled(sr, 16.0, p.surface);
                    ui.painter().rect_stroke(sr, 16.0, egui::Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
                    let sc = egui::pos2(sr.min.x + 16.0, sr.center().y);
                    ui.painter().circle_stroke(sc - egui::vec2(1.0, 1.0), 4.2, egui::Stroke::new(1.4_f32, p.ink_muted));
                    ui.painter().line_segment([sc + egui::vec2(2.0, 2.0), sc + egui::vec2(5.2, 5.2)], egui::Stroke::new(1.4_f32, p.ink_muted));
                    let edit_r = egui::Rect::from_min_max(
                        egui::pos2(sr.min.x + 28.0, sr.min.y + 4.0),
                        egui::pos2(sr.max.x - 10.0, sr.max.y - 4.0),
                    );
                    ui.put(
                        edit_r,
                        egui::TextEdit::singleline(&mut self.plugins_search)
                            .hint_text("Search extensions...")
                            .frame(false)
                            .text_color(p.ink),
                    );

                    // Inline live progress bar (updates / installs)
                    if !self.ext_progress_state.is_empty() {
                        ui.add_space(6.0);
                        let is_err = self.ext_progress_state == "error";
                        let is_done = self.ext_progress_state == "done";
                        egui::Frame::new()
                            .fill(p.surface)
                            .stroke(egui::Stroke::new(1.0_f32, if is_err { p.error } else { p.border }))
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(truncate_chars(&self.ext_progress_msg, 36))
                                            .size(10.8)
                                            .color(if is_err { p.error } else { p.ink }),
                                    );
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if ui.small_button("×").clicked() {
                                            dismiss_prog = true;
                                        }
                                        let pct_lbl = if is_done {
                                            "Done".to_string()
                                        } else if is_err {
                                            "Err".to_string()
                                        } else {
                                            format!("{}%", self.ext_progress_pct)
                                        };
                                        ui.label(egui::RichText::new(pct_lbl).size(10.0).color(p.ink_muted));
                                    });
                                });
                                let bw = ui.available_width();
                                let (tr, _) = ui.allocate_exact_size(egui::vec2(bw, 4.5), egui::Sense::hover());
                                ui.painter().rect_filled(tr, 2.5, p.border);
                                let frac = (self.ext_progress_pct as f32 / 100.0).clamp(0.08, 1.0);
                                let fill_col = if is_err {
                                    p.error
                                } else if is_done {
                                    egui::Color32::from_rgb(0x16, 0xA3, 0x4A)
                                } else {
                                    p.accent
                                };
                                ui.painter().rect_filled(
                                    egui::Rect::from_min_size(tr.min, egui::vec2(bw * frac, tr.height())),
                                    2.5,
                                    fill_col,
                                );
                            });
                    }

                    if self.extensions_dirty {
                        ui.add_space(6.0);
                        if widgets::vane_accent_pill_button(ui, pop_ctx, "Reload Active Tab to Apply", true, p).clicked() {
                            do_reload = true;
                        }
                    }
                    ui.add_space(8.0);

                    let list_h = (ui.available_height() - 48.0).max(110.0);
                    egui::ScrollArea::vertical().max_height(list_h).show(ui, |ui| {
                        if ordered.is_empty() && self.extension_errors.is_empty() {
                            ui.add_space(18.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(if q.is_empty() {
                                        "No extensions installed yet."
                                    } else {
                                        "No extensions match your search."
                                    })
                                    .size(12.2)
                                    .color(p.ink_muted),
                                );
                            });
                        }
                        for &(idx, is_pinned) in &ordered {
                            let ext = &self.extensions[idx];
                            let is_ubol = ext.id.to_ascii_lowercase().contains("ublock")
                                || ext.manifest.name.to_ascii_lowercase().contains("ublock");
                            // Lazy-decode raster icon texture once per rescan
                            if !self.ext_icon_textures.contains_key(&ext.id) {
                                if let Some(ip) = ext.icon_path() {
                                    if let Some(tex) = decode_ext_icon_texture(pop_ctx, &ext.id, &ip) {
                                        self.ext_icon_textures.insert(ext.id.clone(), tex);
                                    }
                                }
                            }
                            let icon_tex = self.ext_icon_textures.get(&ext.id);
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    if is_pinned {
                                        lerp_color(p.border, p.accent, 0.42)
                                    } else {
                                        p.border
                                    },
                                ))
                                .corner_radius(egui::CornerRadius::same(12))
                                .inner_margin(egui::Margin::symmetric(10, 9))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let (ic_r, _) = ui.allocate_exact_size(
                                            egui::vec2(30.0, 30.0),
                                            egui::Sense::hover(),
                                        );
                                        if let Some(tex) = icon_tex {
                                            ui.painter().image(
                                                tex.id(),
                                                ic_r,
                                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                egui::Color32::WHITE,
                                            );
                                        } else {
                                            ui.painter().rect_filled(ic_r, 8.0, p.accent_soft);
                                            let initial = ext
                                                .manifest
                                                .name
                                                .chars()
                                                .next()
                                                .unwrap_or('E')
                                                .to_ascii_uppercase()
                                                .to_string();
                                            ui.painter().text(
                                                ic_r.center(),
                                                egui::Align2::CENTER_CENTER,
                                                initial,
                                                egui::FontId::proportional(13.5),
                                                p.accent,
                                            );
                                        }
                                        ui.add_space(2.0);
                                        let text_w = (ui.available_width() - 96.0).max(80.0);
                                        ui.vertical(|ui| {
                                            ui.set_max_width(text_w);
                                            ui.label(
                                                egui::RichText::new(truncate_chars(&ext.manifest.name, 26))
                                                    .size(12.6)
                                                    .strong()
                                                    .color(if ext.enabled { p.ink } else { p.ink_muted }),
                                            );
                                            let meta_tail = if is_ubol {
                                                "Official".to_string()
                                            } else {
                                                format!("MV{}", ext.manifest.manifest_version)
                                            };
                                            ui.label(
                                                egui::RichText::new(format!("v{} · {}", ext.manifest.version, meta_tail))
                                                    .size(10.4)
                                                    .color(p.ink_muted),
                                            );
                                        });
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;
                                            let mut en = ext.enabled;
                                            if safari_toggle(ui, pop_ctx, egui::Id::new(("pop_ext_sw", &ext.id)), &mut en, p) {
                                                toggle_ext_id = Some(ext.id.clone());
                                            }
                                            let pin_lbl = if is_pinned { "Unpin" } else { "Pin" };
                                            if widgets::vane_chip_button(ui, pop_ctx, pin_lbl, is_pinned, p).clicked() {
                                                pin_ext_id = Some(ext.id.clone());
                                            }
                                            if is_ubol && widgets::vane_chip_button(ui, pop_ctx, "Dash", false, p).clicked() {
                                                open_ubol_dash = true;
                                            }
                                        });
                                    });
                                });
                            ui.add_space(6.0);
                        }
                        for err in &self.extension_errors {
                            ui.label(
                                egui::RichText::new(format!("{}: {}", err.folder, err.message))
                                    .size(11.0)
                                    .color(p.error),
                            );
                        }
                    });

                    ui.add_space(8.0);
                    // Footer dock: Manage Extensions | Update | Web Store
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        if widgets::vane_accent_pill_button(ui, pop_ctx, "Manage Extensions", true, p).clicked() {
                            manage_in_tab = true;
                        }
                        if widgets::vane_chip_button(ui, pop_ctx, "Update", false, p).clicked() {
                            do_update_all = true;
                        }
                        if widgets::vane_chip_button(ui, pop_ctx, "Web Store", false, p).clicked() {
                            open_webstore = true;
                        }
                    });
                });
        });

        if dismiss_prog {
            self.ext_progress_state.clear();
            self.ext_progress_pct = 0;
            self.ext_progress_msg.clear();
        }
        if close_pop {
            self.plugins_popover_open = false;
        }
        if do_rescan {
            self.rescan_extensions();
        }
        if do_reload {
            self.extensions_dirty = false;
            self.reload_tab_fresh(focused_id, frame);
        }
        if let Some(id) = toggle_ext_id {
            self.toggle_extension_by_id(&id);
        }
        if let Some(pid) = pin_ext_id {
            if let Some(pos) = self
                .state
                .pinned_extension_ids
                .iter()
                .position(|x| x.eq_ignore_ascii_case(&pid))
            {
                self.state.pinned_extension_ids.remove(pos);
            } else {
                self.state.pinned_extension_ids.push(pid);
            }
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if open_ubol_dash {
            self.plugins_popover_open = false;
            if let Some(dash_url) = self.engine.discover_ubol_dashboard_url() {
                let id = self.open_new_tab(&dash_url, true);
                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
            } else {
                self.set_notice(
                    "Visit any web page first to wake uBlock Origin Lite, then open its dashboard.",
                    false,
                );
            }
        }
        if do_update_all {
            let ver = self
                .ublock_extension_index()
                .map(|i| self.extensions[i].manifest.version.clone())
                .unwrap_or_else(|| "0.0.0".to_string());
            self.adblock_checker
                .check_with_auto(ver, true, self.extensions_dir.clone());
            let mut ids = vec![vane_engine::UBLOCK_LITE_CWS_ID.to_string()];
            for ext in &self.extensions {
                if let Some(cid) = ext.cws_id() {
                    if !ids.iter().any(|x| x.eq_ignore_ascii_case(&cid)) {
                        ids.push(cid);
                    }
                }
            }
            self.ext_check_total = ids.len();
            self.ext_check_done = 0;
            self.ext_check_ok = 0;
            self.ext_check_fail = 0;
            for id in &ids {
                let _ = self.cws_installer.install(id, None);
            }
            self.push_ext_progress(
                "working",
                14,
                &format!("Checking {} extension(s) for updates...", ids.len()),
            );
        }
        if open_webstore {
            self.plugins_popover_open = false;
            let id = self.open_new_tab("https://chromewebstore.google.com/", true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
        if manage_in_tab {
            self.plugins_popover_open = false;
            self.open_or_focus_internal_tab("vane://extensions", frame);
        }
    }

    /// Proper Chrome / Edge / Safari-grade Settings window using TopBottomPanel + SidePanel + CentralPanel.
    fn render_settings_window_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or_else(|| {
                egui::Rect::from_min_size(egui::pos2(120.0, 80.0), egui::vec2(1320.0, 820.0))
            });
        let win_w = 900.0_f32;
        let win_h = 620.0_f32;
        let pos_x = (root_rect.center().x - win_w * 0.5).max(40.0).round();
        let pos_y = (root_rect.center().y - win_h * 0.5).max(40.0).round();

        let mut close_win = false;
        let mut open_in_tab = false;
        let mut set_mode: Option<ThemeMode> = None;
        let mut set_accent: Option<AccentTheme> = None;
        let mut set_engine: Option<SearchEngine> = None;
        let mut set_dns: Option<DnsProvider> = None;
        let mut apply_proxy = false;
        let mut clear_proxy = false;
        let mut toggle_dnt = false;
        let mut toggle_cookies = false;
        let mut toggle_drm = false;
        let mut toggle_media_pill = false;
        let mut open_private = false;
        let mut clear_cache = false;
        let mut set_startup: Option<StartupMode> = None;
        let mut toggle_pins = false;
        let mut toggle_recent = false;
        let mut toggle_sidebar = false;
        let mut apply_dl_dir = false;
        let mut reset_dl_dir = false;
        let mut open_dl_panel = false;
        let mut open_dl_tab = false;
        let mut clear_hist = false;
        let mut clear_dl = false;
        let mut toggle_shield = false;
        let mut add_block_host = false;
        let mut rm_block_host: Option<usize> = None;
        let mut set_idle_secs: Option<u64> = None;
        let mut reset_split_ratio = false;
        let mut toggle_ext_id: Option<String> = None;
        let mut do_rescan = false;
        let mut do_reload = false;
        let mut open_ext_tab = false;
        let mut zoom_delta: Option<Option<f64>> = None;
        let mut sleep_now = false;
        let mut open_devtools = false;
        let mut sidebar_w_changed = false;
        let mut toggle_split_now = false;
        let mut root_dirty = false;
        let mut feedback_msg: Option<String> = None;

        let zoom_pct = self
            .tab_index(focused_id)
            .map(|i| (self.state.tabs[i].zoom * 100.0).round() as i32)
            .unwrap_or(100);
        let cur_url = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].url.clone())
            .unwrap_or_else(|| "vane://newtab".to_string());

        let vp_id = egui::ViewportId::from_hash_of("vane_settings_window");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Settings")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(true)
            .with_active(true)
            .with_position(egui::pos2(pos_x, pos_y))
            .with_inner_size(egui::vec2(win_w, win_h));

        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        ctx.show_viewport_immediate(vp_id, builder, |win_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Settings", dark, border_rgb);
            if win_ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_win = true;
            }

            // Apply calibrated Design Style visuals inside Settings window with generous spacing
            theme::apply_with_style(
                win_ctx,
                self.state.theme,
                self.state.accent,
                &self.state.custom_accent_hex,
                &self.state.custom_sidebar_hex,
                &self.state.custom_tab_hex,
                &self.state.custom_handle_hex,
                self.state.window_surface_style,
            );
            win_ctx.style_mut(|st| {
                st.spacing.item_spacing = egui::vec2(8.0, 6.0);
                st.spacing.button_padding = egui::vec2(12.0, 5.0);
                st.visuals.window_stroke = egui::Stroke::NONE;
            });
            egui::TopBottomPanel::top("settings_hdr")
                .resizable(false)
                .exact_height(54.0)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(p.frame_bg)
                        .inner_margin(egui::Margin::symmetric(16, 10)),
                )
                .show(win_ctx, |ui| {
                    let hrect = ui.max_rect().expand2(egui::vec2(16.0, 10.0));
                    ui.painter().line_segment(
                        [egui::pos2(hrect.min.x, hrect.max.y - 0.5), egui::pos2(hrect.max.x, hrect.max.y - 0.5)],
                        egui::Stroke::new(1.0_f32, p.hairline),
                    );
                    ui.horizontal_centered(|ui| {
                        draw_vane_logo(ui, 22.0, p);
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Settings").size(15.5).strong().color(p.ink));
                        ui.add_space(16.0);

                        // Live Settings search bar
                        let search_w = 240.0_f32;
                        let srect = egui::Rect::from_min_size(
                            ui.cursor().min,
                            egui::vec2(search_w, 30.0),
                        );
                        paint_elevated_pill(
                            ui.painter(),
                            srect,
                            15.0,
                            p.surface_active,
                            p.border,
                            0.0,
                        );
                        ui.allocate_ui_with_layout(
                            egui::vec2(search_w, 30.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.add_space(10.0);
                                draw_search_icon(
                                    ui.painter(),
                                    ui.cursor().min + egui::vec2(6.0, 15.0),
                                    5.2,
                                    p.ink_muted,
                                );
                                ui.add_space(18.0);
                                ui.add_sized(
                                    [search_w - 42.0, 22.0],
                                    egui::TextEdit::singleline(&mut self.settings_search)
                                        .frame(false)
                                        .hint_text("Search settings..."),
                                );
                            },
                        );

                        // Live Settings feedback pill (auto-fades after 4s)
                        if let Some((ref msg, at)) = self.settings_feedback {
                            if at.elapsed() < Duration::from_secs(4) {
                                let pill_w = ((msg.chars().count() as f32) * 6.0 + 28.0).clamp(110.0, 260.0);
                                let (fr, _) = ui.allocate_exact_size(egui::vec2(pill_w, 24.0), egui::Sense::hover());
                                ui.painter().rect_filled(fr, 12.0, p.accent_soft);
                                ui.painter().text(
                                    fr.center(),
                                    egui::Align2::CENTER_CENTER,
                                    truncate_chars(&format!("✓ {msg}"), 38),
                                    egui::FontId::proportional(11.0),
                                    p.accent,
                                );
                                win_ctx.request_repaint_after(Duration::from_millis(250));
                            }
                        }

                        // Draggable spacer
                        let drag_w = (ui.available_width() - 134.0).max(16.0);
                        let (_, drag_r) =
                            ui.allocate_exact_size(egui::vec2(drag_w, 30.0), egui::Sense::drag());
                        if drag_r.drag_started() {
                            win_ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if draw_win_caption_btn(ui, WinBtn::Close, 28.0, 28.0, p).clicked() {
                                close_win = true;
                            }
                            ui.add_space(6.0);
                            if widgets::vane_chip_button(ui, win_ctx, "Open in Tab", false, p).clicked() {
                                open_in_tab = true;
                            }
                        });
                    });
                });

            // Left category rail — macOS System Settings colorful icon badges + solid #007AFF active pill
            egui::SidePanel::left("settings_rail")
                .resizable(false)
                .exact_width(214.0)
                .show_separator_line(false)
                .frame(
                    egui::Frame::new()
                        .fill(if dark {
                            egui::Color32::from_rgb(0x23, 0x23, 0x26)
                        } else {
                            egui::Color32::from_rgb(0xEC, 0xEC, 0xF0)
                        })
                        .inner_margin(egui::Margin::symmetric(10, 14)),
                )
                .show(win_ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (group_lbl, items) in [
                        (
                            "GENERAL",
                            vec![
                                (SettingsSection::General, egui::Color32::from_rgb(0x64, 0x74, 0x8B), SettingsIcon::General, "General"),
                                (SettingsSection::Appearance, egui::Color32::from_rgb(0x25, 0x63, 0xEB), SettingsIcon::Appearance, "Appearance"),
                            ],
                        ),
                        (
                            "SECURITY & MEDIA",
                            vec![
                                (SettingsSection::Vault, egui::Color32::from_rgb(0x58, 0x56, 0xD6), SettingsIcon::Vault, "Vault & 2FA"),
                                (SettingsSection::Privacy, egui::Color32::from_rgb(0x16, 0xA3, 0x4A), SettingsIcon::Privacy, "Privacy & Shield"),
                                (SettingsSection::Media, egui::Color32::from_rgb(0xE1, 0x1D, 0x48), SettingsIcon::Media, "Vane Acoustics"),
                            ],
                        ),
                        (
                            "WORKSPACE",
                            vec![
                                (SettingsSection::Pdf, egui::Color32::from_rgb(0xEA, 0x58, 0x0C), SettingsIcon::Pdf, "Productivity"),
                                (SettingsSection::Downloads, egui::Color32::from_rgb(0x02, 0x84, 0xC7), SettingsIcon::Downloads, "Downloads"),
                                (SettingsSection::Tabs, egui::Color32::from_rgb(0xD9, 0x77, 0x06), SettingsIcon::Tabs, "Tabs & Perf"),
                                (SettingsSection::Extensions, egui::Color32::from_rgb(0x7C, 0x3A, 0xED), SettingsIcon::Extensions, "Extensions"),
                            ],
                        ),
                        (
                            "SYSTEM",
                            vec![
                                (SettingsSection::About, egui::Color32::from_rgb(0x47, 0x55, 0x69), SettingsIcon::About, "Developer & About"),
                            ],
                        ),
                    ] {
                        widgets::settings_group_header(ui, group_lbl, p);
                        for (sec, bg, icon, label) in items {
                            let active = self.settings_search.trim().is_empty()
                                && self.settings_section == sec;
                            if widgets::apple_sidebar_row(ui, win_ctx, bg, label, icon, active, p).clicked() {
                                self.settings_search.clear();
                                self.settings_section = sec;
                            }
                        }
                    }
                });

            // Right content pane (macOS / Safari System Preferences grouped inset canvas)
            let sf_bg = if dark {
                egui::Color32::from_rgb(0x1C, 0x1C, 0x1E)
            } else {
                egui::Color32::from_rgb(0xF5, 0xF5, 0xF7)
            };
            let sf_card_bg = if dark {
                egui::Color32::from_rgb(0x28, 0x28, 0x2B)
            } else {
                egui::Color32::WHITE
            };
            let sf_card_border = if dark {
                egui::Color32::from_rgb(0x3A, 0x3A, 0x3E)
            } else {
                egui::Color32::from_rgb(0xE2, 0xE2, 0xE7)
            };
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(sf_bg)
                        .inner_margin(egui::Margin::same(24)),
                )
                .show(win_ctx, |ui| {
                    let q = self.settings_search.trim().to_ascii_lowercase();
                    let searching = !q.is_empty();
                    let active_section = self.settings_section;
                    let show_sec = |sec: SettingsSection, keywords: &str| -> bool {
                        if !searching {
                            active_section == sec
                        } else {
                            keywords.contains(&q)
                        }
                    };

                    let card = |ui: &mut egui::Ui, body: &mut dyn FnMut(&mut egui::Ui)| {
                        egui::Frame::new()
                            .fill(sf_card_bg)
                            .stroke(egui::Stroke::new(1.0_f32, sf_card_border))
                            .corner_radius(egui::CornerRadius::same(12))
                            .inner_margin(egui::Margin::symmetric(16, 13))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                body(ui);
                            });
                        ui.add_space(10.0);
                    };

                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.vertical(|ui| {
                            if show_sec(
                                SettingsSection::General,
                                "general search engine google duckduckgo bing brave startpage startup restore newtab pins recent",
                            ) {
                                ui.label(
                                    egui::RichText::new("General & Startup")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Default Search Engine").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Used when searching from the sidebar or floating pill.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    let eng_labels: Vec<&str> = SearchEngine::ALL.iter().map(|e| e.label()).collect();
                                    let cur_eng = SearchEngine::ALL
                                        .iter()
                                        .position(|e| *e == self.state.search_engine)
                                        .unwrap_or(0);
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_search_engine"),
                                        &eng_labels,
                                        cur_eng,
                                        p,
                                    ) {
                                        set_engine = Some(SearchEngine::ALL[pick]);
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("On Startup").strong());
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        for mode in [StartupMode::RestoreSession, StartupMode::NewTab] {
                                            if ui
                                                .selectable_label(
                                                    self.state.startup_mode == mode,
                                                    mode.label(),
                                                )
                                                .clicked()
                                            {
                                                set_startup = Some(mode);
                                            }
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("New Tab Page").strong());
                                    ui.add_space(6.0);
                                    let mut pins = self.state.show_newtab_pins;
                                    if ui
                                        .checkbox(&mut pins, "Show logo-only pinned favorites")
                                        .changed()
                                    {
                                        toggle_pins = true;
                                    }
                                    let mut rec = self.state.show_newtab_recent;
                                    if ui.checkbox(&mut rec, "Show recent visits").changed() {
                                        toggle_recent = true;
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Start Page Media Insights").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Zero-tracking Tech, World & Culture RSS feed.",
                                        )
                                        .size(11.5)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        for mode in NewsFeedMode::ALL {
                                            if ui
                                                .selectable_label(
                                                    self.state.news_feed_mode == mode,
                                                    mode.label(),
                                                )
                                                .clicked()
                                            {
                                                self.state.news_feed_mode = mode;
                                                if mode != NewsFeedMode::Off && self.news_items.is_empty() {
                                                    self.news_fetcher.request_refresh();
                                                }
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                        }
                                        if ui.small_button("Refresh").clicked() {
                                            self.news_fetcher.request_refresh();
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Universal Search (Ctrl+Space)").strong());
                                    ui.add_space(4.0);
                                    let mut qsh = self.state.quick_search_show_history;
                                    if ui.checkbox(&mut qsh, "Show history suggestions").changed() {
                                        self.state.quick_search_show_history = qsh;
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                    let mut qss = self.state.quick_search_site_default;
                                    if ui.checkbox(&mut qss, "Default to active tab site search (e.g. YouTube)").changed() {
                                        self.state.quick_search_site_default = qss;
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                });
                            }

                            if show_sec(
                                SettingsSection::Appearance,
                                "appearance theme light dark accent cloud blossom sage lavender paper sidebar width zoom",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(
                                    egui::RichText::new("Appearance")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Window Surface & Design Style").strong());
                                    ui.label(
                                        egui::RichText::new(match self.state.window_surface_style {
                                            WindowSurfaceStyle::Opaque => "Crisp solid opaque frame (zero translucency overhead).",
                                            WindowSurfaceStyle::Transparent => "Translucent Acrylic backdrop powered by window-vibrancy.",
                                            WindowSurfaceStyle::Glass => "Native Windows 11 Mica wallpaper-tinted glass via window-vibrancy.",
                                            WindowSurfaceStyle::LiquidGlass => "Tabbed Acrylic glass with specular tinted frame highlights.",
                                            WindowSurfaceStyle::MaterialYou => "Google Material 3 dynamic HCT tonal roles via material-colors.",
                                        })
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                        for st in WindowSurfaceStyle::ALL {
                                            let active = self.state.window_surface_style == st;
                                            let clicked = if active {
                                                widgets::apple_primary_button(ui, win_ctx, st.label(), p).clicked()
                                            } else {
                                                widgets::apple_button(ui, win_ctx, st.label(), p).clicked()
                                            };
                                            if clicked {
                                                self.state.window_surface_style = st;
                                                self.surface_style_applied = None;
                                                theme::apply_with_style(
                                                    ctx,
                                                    self.state.theme,
                                                    self.state.accent,
                                                    &self.state.custom_accent_hex,
                                                    &self.state.custom_sidebar_hex,
                                                    &self.state.custom_tab_hex,
                                                    &self.state.custom_handle_hex,
                                                    st,
                                                );
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Theme Mode").strong());
                                    ui.add_space(6.0);
                                    let cur_tm = if self.state.theme == ThemeMode::Paper { 0 } else { 1 };
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_theme_mode"),
                                        &["Light", "Dark"],
                                        cur_tm,
                                        p,
                                    ) {
                                        set_mode = Some(if pick == 0 {
                                            ThemeMode::Paper
                                        } else {
                                            ThemeMode::Ink
                                        });
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Browser Colors & Themes").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Customize Accent, Sidebar, Tabs, and Handles independently or apply a curated theme.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(egui::RichText::new("Recommended Themes").size(11.5).color(p.ink_muted));
                                    ui.add_space(4.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                        for preset in color_wheel::RECOMMENDED_THEMES {
                                            let sw_rgb = theme::parse_hex_rgb(preset.accent).unwrap_or([0x25, 0x63, 0xEB]);
                                            let sw_col = egui::Color32::from_rgb(sw_rgb[0], sw_rgb[1], sw_rgb[2]);
                                            let is_cur = self.state.custom_accent_hex.eq_ignore_ascii_case(preset.accent);
                                            let (sr, sresp) = ui.allocate_exact_size(
                                                egui::vec2(88.0, 28.0),
                                                egui::Sense::click(),
                                            );
                                            if sresp.hovered() {
                                                win_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                            }
                                            ui.painter().rect_filled(
                                                sr,
                                                14.0,
                                                if is_cur { p.accent_soft } else { p.surface },
                                            );
                                            ui.painter().rect_stroke(
                                                sr,
                                                14.0,
                                                egui::Stroke::new(1.0_f32, if is_cur { p.accent } else { p.border }),
                                                egui::StrokeKind::Inside,
                                            );
                                            ui.painter().circle_filled(
                                                egui::pos2(sr.min.x + 13.0, sr.center().y),
                                                6.5,
                                                sw_col,
                                            );
                                            ui.painter().text(
                                                egui::pos2(sr.min.x + 25.0, sr.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                preset.name,
                                                egui::FontId::proportional(11.5),
                                                p.ink,
                                            );
                                            if sresp.clicked() {
                                                self.state.custom_accent_hex = preset.accent.to_string();
                                                self.state.custom_sidebar_hex = preset.sidebar.to_string();
                                                self.state.custom_tab_hex = preset.tab.to_string();
                                                self.state.custom_handle_hex = preset.handle.to_string();
                                                self.custom_color_rgb = sw_rgb;
                                                theme::apply_with_custom(ctx, self.state.theme, self.state.accent, &self.state.custom_accent_hex);
                                                self.applied_theme = Some((self.state.theme, self.state.accent));
                                                self.window_frame_theme = None;
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                        }
                                    });
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        if let Some(pick) = widgets::apple_segmented(
                                            ui,
                                            win_ctx,
                                            egui::Id::new("seg_color_target"),
                                            &["Accent", "Sidebar", "Tabs", "Handle"],
                                            self.color_target_part,
                                            p,
                                        ) {
                                            self.color_target_part = pick;
                                        }
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            if widgets::vane_chip_button(ui, win_ctx, "Reset All", false, p).clicked() {
                                                self.state.custom_accent_hex.clear();
                                                self.state.custom_sidebar_hex.clear();
                                                self.state.custom_tab_hex.clear();
                                                self.state.custom_handle_hex.clear();
                                                theme::apply_with_custom(ctx, self.state.theme, self.state.accent, "");
                                                self.applied_theme = Some((self.state.theme, self.state.accent));
                                                self.window_frame_theme = None;
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                        });
                                    });
                                    ui.add_space(8.0);
                                    let (part_key, cur_col) = match self.color_target_part {
                                        1 => ("sidebar", p.frame_bg),
                                        2 => ("tab", p.tab_active_bg),
                                        3 => ("handle", p.handle_col),
                                        _ => ("accent", p.accent),
                                    };
                                    ui.horizontal(|ui| {
                                        if let Some(hex) = color_wheel::show_hsv_color_wheel(
                                            ui,
                                            part_key,
                                            cur_col,
                                            p.border,
                                        ) {
                                            self.set_custom_part_color(ctx, part_key, &hex);
                                        }
                                        ui.add_space(14.0);
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Active target: {}",
                                                    match self.color_target_part {
                                                        1 => "Sidebar Frame",
                                                        2 => "Active Tab Pill",
                                                        3 => "Drag Handles",
                                                        _ => "Primary Accent",
                                                    }
                                                ))
                                                .size(12.5)
                                                .strong()
                                                .color(p.ink),
                                            );
                                            ui.label(
                                                egui::RichText::new(color_wheel::color_to_hex(cur_col))
                                                    .monospace()
                                                    .size(12.0)
                                                    .color(p.ink_muted),
                                            );
                                            ui.add_space(6.0);
                                            if let Some(hex) = color_wheel::show_rgb_hex_editor(ui, part_key, cur_col, p) {
                                                self.set_custom_part_color(ctx, part_key, &hex);
                                            }
                                            ui.add_space(4.0);
                                            if widgets::apple_button(ui, win_ctx, "Reset This Target", p).clicked() {
                                                self.set_custom_part_color(ctx, part_key, "reset");
                                            }
                                        });
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                        for accent in AccentTheme::ALL {
                                            let selected = self.state.accent == accent && self.state.custom_accent_hex.is_empty();
                                            let (sr, sresp) = ui.allocate_exact_size(
                                                egui::vec2(82.0, 28.0),
                                                egui::Sense::click(),
                                            );
                                            ui.painter().rect_filled(
                                                sr,
                                                14.0,
                                                if selected { p.surface_active } else { p.surface },
                                            );
                                            ui.painter().rect_stroke(
                                                sr,
                                                14.0,
                                                egui::Stroke::new(1.0_f32, if selected { p.accent } else { p.border }),
                                                egui::StrokeKind::Inside,
                                            );
                                            ui.painter().circle_filled(
                                                egui::pos2(sr.min.x + 13.0, sr.center().y),
                                                6.0,
                                                swatch_color(accent, self.dark_mode()),
                                            );
                                            ui.painter().text(
                                                egui::pos2(sr.min.x + 24.0, sr.center().y),
                                                egui::Align2::LEFT_CENTER,
                                                accent.label(),
                                                egui::FontId::proportional(11.5),
                                                p.ink,
                                            );
                                            if sresp.clicked() {
                                                self.state.custom_accent_hex.clear();
                                                self.state.custom_sidebar_hex.clear();
                                                self.state.custom_tab_hex.clear();
                                                self.state.custom_handle_hex.clear();
                                                set_accent = Some(accent);
                                            }
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Start Page Wallpaper").strong());
                                    ui.label(
                                        egui::RichText::new("Real daily photography with automatic dark scrim for sharp text contrast.")
                                            .size(11.5)
                                            .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        if widgets::apple_button(ui, win_ctx, "None", p).clicked() {
                                            self.state.newtab_wallpaper.clear();
                                            self.cached_wallpaper_data_uri = None;
                                            self.refresh_open_internal_tabs();
                                            self.persist();
                                        }
                                        if widgets::apple_primary_button(ui, win_ctx, "Refresh Daily Photos", p).clicked() {
                                            self.news_fetcher.request_wallpapers();
                                            self.set_notice("Fetching 12 fresh scenic wallpapers...", false);
                                        }
                                        if widgets::apple_button(ui, win_ctx, "Upload Image...", p).clicked() {
                                            if let Some(path) = prompt_open_image_file_dialog() {
                                                let p_str = path.to_string_lossy().to_string();
                                                if let Some(uri) = encode_image_as_data_uri(&path) {
                                                    self.cached_wallpaper_data_uri = Some((p_str.clone(), uri));
                                                    self.state.newtab_wallpaper = p_str;
                                                    self.refresh_open_internal_tabs();
                                                    self.persist();
                                                }
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                    let auto_idx = match self.state.wallpaper_auto_switch.as_str() {
                                        "every_tab" => 1,
                                        "daily" => 2,
                                        _ => 0,
                                    };
                                    if let Some(next_idx) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_wp_auto"),
                                        &["Manual", "Every Tab", "Daily Refresh"],
                                        auto_idx,
                                        p,
                                    ) {
                                        self.state.wallpaper_auto_switch = match next_idx {
                                            1 => "every_tab",
                                            2 => "daily",
                                            _ => "off",
                                        }
                                        .to_string();
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("vElements Adaptive UI").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Persistent responsive density & collision-proof sidebar layout budgets.",
                                        )
                                        .size(11.8)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    let cur_d = match self.state.velements_density {
                                        VElementsDensity::Auto => 0,
                                        VElementsDensity::Compact => 1,
                                        VElementsDensity::Balanced => 2,
                                        VElementsDensity::Spacious => 3,
                                    };
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_velements_density"),
                                        &["Auto", "Compact", "Balanced", "Spacious"],
                                        cur_d,
                                        p,
                                    ) {
                                        self.state.velements_density = VElementsDensity::ALL[pick];
                                        self.persist();
                                        root_dirty = true;
                                        feedback_msg = Some(format!(
                                            "vElements density set to {}",
                                            self.state.velements_density.label()
                                        ));
                                    }
                                    let vp_sz = ctx.screen_rect().size();
                                    let resolved = velements::resolve_tokens(vp_sz, self.state.velements_density);
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Active profile: {} ({:.0} × {:.0}) · Persisted across restarts",
                                            resolved.resolved_density.label(),
                                            vp_sz.x,
                                            vp_sz.y
                                        ))
                                        .size(11.2)
                                        .color(p.ink_muted),
                                    );
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Sidebar").strong());
                                    ui.add_space(6.0);
                                    let mut sb_open = self.state.sidebar_open;
                                    if ui
                                        .checkbox(&mut sb_open, "Show expanded sidebar")
                                        .changed()
                                    {
                                        toggle_sidebar = true;
                                    }
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Width: {:.0} px",
                                                self.state.sidebar_width
                                            ))
                                            .size(12.5)
                                            .color(p.ink_muted),
                                        );
                                        if ui
                                            .add(
                                                egui::Slider::new(
                                                    &mut self.state.sidebar_width,
                                                    220.0..=360.0,
                                                )
                                                .show_value(false),
                                            )
                                            .changed()
                                        {
                                            sidebar_w_changed = true;
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Active Tab Zoom").strong());
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("-").clicked() {
                                            zoom_delta = Some(Some(-0.1));
                                        }
                                        ui.label(format!("{zoom_pct}%"));
                                        if ui.button("+").clicked() {
                                            zoom_delta = Some(Some(0.1));
                                        }
                                        if ui.button("Reset").clicked() {
                                            zoom_delta = Some(None);
                                        }
                                    });
                                });
                            }

                            if show_sec(
                                SettingsSection::Vault,
                                "vault authenticator totp 2fa google password wallet card crypto security",
                            ) {
                                ui.label(egui::RichText::new("Vane Vault & Authenticator").size(19.0).strong().color(p.ink));
                                ui.add_space(4.0);
                                ui.label(egui::RichText::new("Protected locally with Windows DPAPI encryption (profiles/vane_vault.dat).").size(11.8).color(p.ink_muted));
                                ui.add_space(10.0);
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("2FA Authenticator (TOTP)").strong());
                                    ui.label(egui::RichText::new("Paste an otpauth://totp/... URI (Google Authenticator, Authy, Microsoft Authenticator) or a Base32 secret.").size(11.5).color(p.ink_muted));
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let w = (ui.available_width() - 96.0).max(160.0);
                                        ui.add_sized([w, 28.0], egui::TextEdit::singleline(&mut self.vault_otp_input).hint_text("otpauth://totp/... or Base32 secret"));
                                        if widgets::apple_primary_button(ui, win_ctx, "Add 2FA", p).clicked() {
                                            let raw = self.vault_otp_input.trim().to_string();
                                            let id = self.vault.alloc_id();
                                            let res = if raw.to_ascii_lowercase().starts_with("otpauth://") {
                                                parse_otpauth_uri(&raw, id)
                                            } else if vane_core::decode_base32(&raw).is_some() {
                                                Ok(TotpEntry {
                                                    id,
                                                    issuer: "Account".to_string(),
                                                    account: String::new(),
                                                    secret_b32: raw.to_ascii_uppercase(),
                                                    digits: 6,
                                                    period: 30,
                                                })
                                            } else {
                                                Err("Enter a valid otpauth:// URI or Base32 secret.".to_string())
                                            };
                                            match res {
                                                Ok(entry) => {
                                                    self.vault.totp.push(entry);
                                                    self.vault_otp_input.clear();
                                                    let _ = save_vault(&self.vault_path, &self.vault);
                                                    self.set_notice("Authenticator account added & encrypted.", false);
                                                }
                                                Err(e) => self.set_notice(e, true),
                                            }
                                        }
                                    });
                                    let now = now_secs();
                                    let mut rm_totp: Option<u64> = None;
                                    let mut vault_notice: Option<String> = None;
                                    for entry in &self.vault.totp {
                                        if let Some((code, rem)) = generate_totp(&entry.secret_b32, now, entry.digits, entry.period) {
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                ui.label(egui::RichText::new(format!("{} {}", entry.issuer, entry.account)).size(12.2).color(p.ink));
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    if widgets::apple_button(ui, win_ctx, "Remove", p).clicked() {
                                                        rm_totp = Some(entry.id);
                                                    }
                                                    if widgets::apple_button(ui, win_ctx, "Copy", p).clicked() {
                                                        ctx.copy_text(code.clone());
                                                        vault_notice = Some(format!("Copied 2FA code {code}"));
                                                    }
                                                    ui.label(egui::RichText::new(format!("{rem}s")).size(11.0).color(if rem <= 5 { p.error } else { p.ink_muted }));
                                                    ui.label(egui::RichText::new(&code).monospace().strong().size(16.0).color(p.accent));
                                                });
                                            });
                                        }
                                    }
                                    if !self.vault.totp.is_empty() {
                                        win_ctx.request_repaint_after(Duration::from_secs(1));
                                    }
                                    if let Some(msg) = vault_notice {
                                        self.set_notice(msg, false);
                                    }
                                    if let Some(rid) = rm_totp {
                                        self.vault.totp.retain(|e| e.id != rid);
                                        let _ = save_vault(&self.vault_path, &self.vault);
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Passwords & Passkey Vault").strong());
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.add_sized([150.0, 26.0], egui::TextEdit::singleline(&mut self.vault_pw_site).hint_text("Site"));
                                        ui.add_sized([140.0, 26.0], egui::TextEdit::singleline(&mut self.vault_pw_user).hint_text("Email/User"));
                                        ui.add_sized([130.0, 26.0], egui::TextEdit::singleline(&mut self.vault_pw_pass).password(true).hint_text("Password"));
                                        if widgets::apple_primary_button(ui, win_ctx, "Save", p).clicked() && !self.vault_pw_site.trim().is_empty() {
                                            let id = self.vault.alloc_id();
                                            self.vault.passwords.push(PasswordEntry {
                                                id,
                                                site: self.vault_pw_site.trim().to_string(),
                                                username: self.vault_pw_user.trim().to_string(),
                                                password: self.vault_pw_pass.clone(),
                                                notes: String::new(),
                                            });
                                            self.vault_pw_site.clear();
                                            self.vault_pw_user.clear();
                                            self.vault_pw_pass.clear();
                                            let _ = save_vault(&self.vault_path, &self.vault);
                                        }
                                    });
                                    let mut rm_pw = None;
                                    let mut pw_copied = false;
                                    for pw in &self.vault.passwords {
                                        ui.add_space(4.0);
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(format!("{} · {}", pw.site, pw.username)).size(12.0));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if widgets::apple_button(ui, win_ctx, "Delete", p).clicked() { rm_pw = Some(pw.id); }
                                                if widgets::apple_button(ui, win_ctx, "Copy Pass", p).clicked() {
                                                    ctx.copy_text(pw.password.clone());
                                                    pw_copied = true;
                                                }
                                            });
                                        });
                                    }
                                    if pw_copied {
                                        self.set_notice("Password copied.", false);
                                    }
                                    if let Some(id) = rm_pw {
                                        self.vault.passwords.retain(|e| e.id != id);
                                        let _ = save_vault(&self.vault_path, &self.vault);
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Wallet & Payment Cards").strong());
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.add_sized([120.0, 26.0], egui::TextEdit::singleline(&mut self.vault_wallet_label).hint_text("Label (Visa/ETH)"));
                                        ui.add_sized([110.0, 26.0], egui::TextEdit::singleline(&mut self.vault_wallet_sub).hint_text("Network/Name"));
                                        ui.add_sized([180.0, 26.0], egui::TextEdit::singleline(&mut self.vault_wallet_val).hint_text("Number / Address"));
                                        if widgets::apple_primary_button(ui, win_ctx, "Add", p).clicked() && !self.vault_wallet_val.trim().is_empty() {
                                            let id = self.vault.alloc_id();
                                            let is_crypto = self.vault_wallet_val.trim().starts_with("0x") || self.vault_wallet_val.trim().len() > 26;
                                            self.vault.wallet.push(WalletEntry {
                                                id,
                                                kind: if is_crypto { WalletKind::Crypto } else { WalletKind::Card },
                                                label: self.vault_wallet_label.trim().to_string(),
                                                subtitle: self.vault_wallet_sub.trim().to_string(),
                                                value: self.vault_wallet_val.trim().to_string(),
                                                expiry: String::new(),
                                            });
                                            self.vault_wallet_label.clear();
                                            self.vault_wallet_sub.clear();
                                            self.vault_wallet_val.clear();
                                            let _ = save_vault(&self.vault_path, &self.vault);
                                        }
                                    });
                                    let mut rm_w = None;
                                    let mut w_copied = false;
                                    for w in &self.vault.wallet {
                                        ui.add_space(4.0);
                                        let masked = if w.value.len() > 8 {
                                            format!("•••• {}", &w.value[w.value.len() - 4..])
                                        } else {
                                            w.value.clone()
                                        };
                                        ui.horizontal(|ui| {
                                            ui.label(format!("{} ({}) · {masked}", w.label, w.kind.label()));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if widgets::apple_button(ui, win_ctx, "Remove", p).clicked() { rm_w = Some(w.id); }
                                                if widgets::apple_button(ui, win_ctx, "Copy", p).clicked() {
                                                    ctx.copy_text(w.value.clone());
                                                    w_copied = true;
                                                }
                                            });
                                        });
                                    }
                                    if w_copied {
                                        self.set_notice("Wallet entry copied.", false);
                                    }
                                    if let Some(id) = rm_w {
                                        self.vault.wallet.retain(|e| e.id != id);
                                        let _ = save_vault(&self.vault_path, &self.vault);
                                    }
                                });
                            }

                            if show_sec(
                                SettingsSection::Pdf,
                                "productivity notes vane notes pdf studio reader editor annotate sign redact workspace",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(egui::RichText::new("Vane Productivity").size(19.0).strong().color(p.ink));
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new("Built-in local-first workspace apps designed for focused reading and writing.")
                                        .size(12.2)
                                        .color(p.ink_muted),
                                );
                                ui.add_space(12.0);
                                let note_count = self.notes_store.notes.iter().filter(|n| !n.deleted).count();
                                let folder_count = self.notes_store.folders.len();
                                card(ui, &mut |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Vane Notes").size(14.0).strong().color(p.ink));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(
                                                egui::RichText::new(format!("{note_count} note(s) · {folder_count} folder(s)"))
                                                    .size(11.4)
                                                    .color(p.ink_muted),
                                            );
                                        });
                                    });
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new("Three-pane macOS-style notes with folders, date grouping, rich formatting, checklists, tables, web clipping, and Markdown export. Stored locally on your device.")
                                            .size(12.0)
                                            .color(p.ink_muted),
                                    );
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        if widgets::apple_primary_button(ui, win_ctx, "Open Vane Notes", p).clicked() {
                                            let id = self.open_new_tab("vane://notes", true);
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                            close_win = true;
                                        }
                                        if widgets::apple_button(ui, win_ctx, "New Note", p).clicked() {
                                            let ts = now_secs();
                                            self.notes_store.notes.insert(0, NoteItem {
                                                id: format!("note-{ts}"),
                                                folder_id: "notes".to_string(),
                                                title: "Untitled Note".to_string(),
                                                body_html: "<p></p>".to_string(),
                                                pinned: false,
                                                created_secs: ts,
                                                updated_secs: ts,
                                                source_url: String::new(),
                                                deleted: false,
                                            });
                                            let _ = save_notes_atomic(&self.notes_path, &self.notes_store);
                                            let id = self.open_new_tab("vane://notes", true);
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                            close_win = true;
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Vane PDF Studio").size(14.0).strong().color(p.ink));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let mut en = self.state.pdf_studio_enabled;
                                            if safari_toggle(ui, win_ctx, egui::Id::new("tg_pdf_en"), &mut en, p) {
                                                self.state.pdf_studio_enabled = en;
                                                self.persist();
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new("Professional PDF reading and editing with Pen, Highlighter, Shapes, Text, Redact, Signature Pad, Rotate, Dark Read, and lossless PDF export.")
                                            .size(12.0)
                                            .color(p.ink_muted),
                                    );
                                    ui.add_space(10.0);
                                    ui.horizontal(|ui| {
                                        if widgets::apple_primary_button(ui, win_ctx, "Open PDF Studio", p).clicked() {
                                            let id = self.open_new_tab("vane://pdf", true);
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                            close_win = true;
                                        }
                                        if widgets::apple_button(ui, win_ctx, "Add to Explorer Menu", p).clicked() {
                                            if let Ok(exe) = std::env::current_exe() {
                                                match register_windows_pdf_context_menu(&exe) {
                                                    Ok(()) => self.set_notice("Registered 'Open with Vane PDF Studio' in Windows Explorer.", false),
                                                    Err(e) => self.set_notice(e, true),
                                                }
                                            }
                                        }
                                    });
                                });
                            }

                            if show_sec(
                                SettingsSection::Privacy,
                                "privacy shield ublock adblock tracker ad block domain clear history browsing data",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(
                                    egui::RichText::new("Privacy & Shield")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                let ublock_idx = self.ublock_extension_index();
                                let ublock_on = ublock_idx.is_some_and(|i| self.extensions[i].enabled);
                                if let Some(idx) = ublock_idx {
                                    let ext_name = self.extensions[idx].manifest.name.clone();
                                    let ext_ver = self.extensions[idx].manifest.version.clone();
                                    let ext_id = self.extensions[idx].id.clone();
                                    card(ui, &mut |ui| {
                                        let mut en = ublock_on;
                                        if ui
                                            .checkbox(
                                                &mut en,
                                                format!("Official Adblocker: {ext_name} (v{ext_ver})"),
                                            )
                                            .changed()
                                        {
                                            toggle_ext_id = Some(ext_id.clone());
                                        }
                                    ui.add_space(6.0);
                                    if ui
                                        .button(if self.state.adblock_auto_update {
                                            "Auto-Update: On"
                                        } else {
                                            "Auto-Update: Off"
                                        })
                                        .clicked()
                                    {
                                        self.state.adblock_auto_update =
                                            !self.state.adblock_auto_update;
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.small_button("Update Official uBOL-home").clicked() {
                                            let ver = self
                                                .ublock_extension_index()
                                                .map(|i| self.extensions[i].manifest.version.clone())
                                                .unwrap_or_else(|| "0.0.0".to_string());
                                            self.adblock_status.message =
                                                "Checking official uBlockOrigin/uBOL-home releases..."
                                                    .to_string();
                                            self.adblock_checker.check_with_auto(
                                                ver,
                                                true,
                                                self.extensions_dir.clone(),
                                            );
                                            self.push_ext_progress(
                                                "working",
                                                18,
                                                "Checking official uBlockOrigin/uBOL-home GitHub Releases...",
                                            );
                                        }
                                        if ui.small_button("Open uBOL Dashboard").clicked() {
                                            if let Some(dash_url) = self.engine.discover_ubol_dashboard_url() {
                                                let id = self.open_new_tab(&dash_url, true);
                                                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                            } else {
                                                self.set_notice(
                                                    "Visit any web page first to wake uBlock Origin Lite, then open its dashboard.",
                                                    false,
                                                );
                                            }
                                        }
                                        if ui.small_button("Check Store Listing").clicked() {
                                            let id = self.open_new_tab(
                                                "https://chromewebstore.google.com/detail/ublock-origin-lite/ddkjiahejlhfcafbddmgiahcphecmpfh",
                                                true,
                                            );
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                        }
                                        ui.label(
                                            egui::RichText::new(&self.adblock_status.message)
                                                .size(11.0)
                                                .color(p.ink_muted),
                                        );
                                    });
                                        ui.label(
                                            egui::RichText::new(if ublock_on {
                                                "Built-in JS Shield is automatically disabled while uBlock Origin Lite is active."
                                            } else {
                                                "uBlock Origin Lite is paused; built-in Vane Shield is used as fallback."
                                            })
                                            .size(12.0)
                                            .color(p.ink_muted),
                                        );
                                    });
                                }
                                card(ui, &mut |ui| {
                                    let mut shield_on = self.state.shield.enabled;
                                    if ui
                                        .checkbox(
                                            &mut shield_on,
                                            if ublock_on {
                                                "Fallback JS Shield (auto-paused by uBlock)"
                                            } else {
                                                "Block ads and tracker requests"
                                            },
                                        )
                                        .changed()
                                    {
                                        toggle_shield = true;
                                    }
                                    let mut bp = self.state.block_ad_popups;
                                    if ui
                                        .checkbox(&mut bp, "Auto-block & auto-close ad pop-under tabs")
                                        .changed()
                                    {
                                        self.state.block_ad_popups = bp;
                                        self.sync_vane_shield_engine();
                                        self.persist();
                                    }
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} tracker request(s) blocked by built-in Shield.",
                                            self.state.total_blocked
                                        ))
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                });
                                card(ui, &mut |ui| {
                                    ui.label(
                                        egui::RichText::new("Custom Blocked Domains").strong(),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        let r = ui.add_sized(
                                            [260.0, 28.0],
                                            egui::TextEdit::singleline(&mut self.new_block_host)
                                                .hint_text("tracker.example"),
                                        );
                                        if (r.has_focus() || r.lost_focus())
                                            && ui.input(|i| i.key_pressed(egui::Key::Enter))
                                        {
                                            add_block_host = true;
                                        }
                                        if ui.button("Block").clicked() {
                                            add_block_host = true;
                                        }
                                    });
                                    ui.add_space(6.0);
                                    if self.state.shield.custom_blocked_hosts.is_empty() {
                                        ui.label(
                                            egui::RichText::new("No custom domains added.")
                                                .size(12.0)
                                                .color(p.ink_muted),
                                        );
                                    } else {
                                        for (i, host) in self
                                            .state
                                            .shield
                                            .custom_blocked_hosts
                                            .iter()
                                            .enumerate()
                                        {
                                            ui.horizontal(|ui| {
                                                ui.label(host);
                                                if ui.small_button("Remove").clicked() {
                                                    rm_block_host = Some(i);
                                                }
                                            });
                                        }
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Encrypted DNS (DoH)").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Prevents local ISP DNS tampering and filtering (restart Vane to apply).",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for dns in DnsProvider::ALL {
                                            if ui
                                                .selectable_label(
                                                    self.state.dns_provider == dns,
                                                    dns.label(),
                                                )
                                                .clicked()
                                            {
                                                set_dns = Some(dns);
                                            }
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Network Proxy (Optional)").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Route traffic through an HTTP or SOCKS5 proxy to bypass region/ISP filtering (restart Vane to apply).",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [290.0, 28.0],
                                            egui::TextEdit::singleline(&mut self.proxy_input)
                                                .hint_text("socks5://127.0.0.1:1080"),
                                        );
                                        if ui.button("Apply").clicked() {
                                            apply_proxy = true;
                                        }
                                        if ui.button("Clear").clicked() {
                                            clear_proxy = true;
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Tracking & Cookies").strong());
                                    ui.add_space(6.0);
                                    let mut blk_ck = self.state.block_third_party_cookies;
                                    if ui
                                        .checkbox(
                                            &mut blk_ck,
                                            "Block third-party cookies (restart Vane to apply)",
                                        )
                                        .changed()
                                    {
                                        toggle_cookies = true;
                                    }
                                    let mut dnt = self.state.send_dnt;
                                    if ui.checkbox(&mut dnt, "Send Do Not Track header").changed() {
                                        toggle_dnt = true;
                                    }
                                    ui.add_space(6.0);
                                    if ui.button("Open Veil Tab (Ctrl+Shift+N)").clicked() {
                                        open_private = true;
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Clear Browsing Data").strong());
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui
                                            .button(format!(
                                                "Clear History ({})",
                                                self.state.history.len()
                                            ))
                                            .clicked()
                                        {
                                            clear_hist = true;
                                        }
                                        if ui
                                            .button(format!(
                                                "Clear Downloads ({})",
                                                self.state.downloads.len()
                                            ))
                                            .clicked()
                                        {
                                            clear_dl = true;
                                        }
                                        if ui.button("Clear Cache & Cookies").clicked() {
                                            clear_cache = true;
                                        }
                                    });
                                });
                            }

                            if show_sec(
                                SettingsSection::Media,
                                "media streaming playback pill drm widevine playready netflix spotify disney youtube autoplay",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(
                                    egui::RichText::new("Media & Streaming")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                card(ui, &mut |ui| {
                                    ui.label(
                                        egui::RichText::new("Sidebar Media & Auto-PiP").strong(),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label("Show sidebar media player");
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let mut mp = self.state.show_media_pill;
                                            if safari_toggle(ui, win_ctx, egui::Id::new("tg_media_pill"), &mut mp, p) {
                                                toggle_media_pill = true;
                                            }
                                        });
                                    });
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        ui.label("Auto-PiP playing video when switching tabs");
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let mut ap = self.state.auto_pip_on_switch;
                                            if safari_toggle(ui, win_ctx, egui::Id::new("tg_auto_pip"), &mut ap, p) {
                                                self.state.auto_pip_on_switch = ap;
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                        });
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Vane Acoustics · 10-Band Spatial Audio").strong());
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(
                                                egui::RichText::new(if self.audio_viz_active { "LIVE WASAPI FFT" } else if self.audio_live_level > 0.02 { "LIVE DSP" } else { "READY" })
                                                    .size(10.0)
                                                    .strong()
                                                    .color(if self.audio_viz_active || self.audio_live_level > 0.02 { p.shield_green } else { p.ink_muted }),
                                            );
                                        });
                                    });
                                    ui.add_space(6.0);
                                    let vis_w = ui.available_width().max(260.0);
                                    let (vis_r, _) = ui.allocate_exact_size(egui::vec2(vis_w, 118.0), egui::Sense::hover());
                                    draw_acoustics_visualizer(
                                        ui.painter(),
                                        vis_r,
                                        &self.audio_viz_bands,
                                        &self.audio_viz_peaks,
                                        &self.state.audio_eq_bands,
                                        self.state.audio_boost_pct,
                                        self.state.audio_spatial_mode,
                                        p,
                                    );
                                    if self.audio_viz_active || self.audio_live_level > 0.012 {
                                        win_ctx.request_repaint_after(Duration::from_millis(16));
                                    }
                                    ui.add_space(10.0);
                                    let mut changed_audio = false;
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Preamp Boost: {}%", self.state.audio_boost_pct)).size(12.0));
                                        let mut bf = self.state.audio_boost_pct as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_boost"), &mut bf, 100.0..=400.0, 210.0, p) {
                                            self.state.audio_boost_pct = ((bf / 10.0).round() * 10.0).clamp(100.0, 400.0) as u16;
                                            changed_audio = true;
                                        }
                                    });
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Stereo Width: {}%", self.state.audio_spatial_width)).size(12.0));
                                        let mut wf = self.state.audio_spatial_width as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_width"), &mut wf, 0.0..=200.0, 140.0, p) {
                                            self.state.audio_spatial_width = ((wf / 5.0).round() * 5.0).clamp(0.0, 200.0) as u16;
                                            changed_audio = true;
                                        }
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("Ambience: {}%", self.state.audio_ambience)).size(12.0));
                                        let mut af = self.state.audio_ambience as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_amb"), &mut af, 0.0..=100.0, 110.0, p) {
                                            self.state.audio_ambience = ((af / 5.0).round() * 5.0).clamp(0.0, 100.0) as u16;
                                            changed_audio = true;
                                        }
                                    });
                                    ui.add_space(8.0);
                                    if self.acoustics_stage_tex.is_none() {
                                        self.acoustics_stage_tex = icons::load_stage_3d_texture(win_ctx);
                                    }
                                    let (map_r, _) = ui.allocate_exact_size(egui::vec2(vis_w, 186.0), egui::Sense::hover());
                                    if icons::show_interactive_3d_stage(
                                        ui,
                                        win_ctx,
                                        map_r,
                                        self.acoustics_stage_tex.as_ref(),
                                        &self.audio_viz_bands,
                                        &mut self.state.audio_spatial_width,
                                        &mut self.state.audio_stage_depth,
                                        self.state.audio_tweeter_air,
                                        self.state.audio_sub_bass,
                                        &mut self.state.audio_lr_balance,
                                        &mut self.state.audio_surround_mask,
                                        self.state.audio_headphone_mode,
                                        self.audio_live_level,
                                        p,
                                    ) {
                                        changed_audio = true;
                                    }
                                    ui.add_space(6.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                                        for (bit, lbl) in [(0u8, "FL"), (2, "C"), (1, "FR"), (4, "SL"), (5, "SR"), (3, "SUB")] {
                                            let on = (self.state.audio_surround_mask & (1u8 << bit)) != 0;
                                            if widgets::vane_chip_button(ui, win_ctx, lbl, on, p).clicked() {
                                                self.state.audio_surround_mask ^= 1u8 << bit;
                                                changed_audio = true;
                                            }
                                        }
                                        ui.add_space(6.0);
                                        if widgets::vane_chip_button(ui, win_ctx, "Headphones", self.state.audio_headphone_mode, p).clicked() && !self.state.audio_headphone_mode {
                                            self.state.audio_headphone_mode = true;
                                            changed_audio = true;
                                        }
                                        if widgets::vane_chip_button(ui, win_ctx, "Speakers", !self.state.audio_headphone_mode, p).clicked() && self.state.audio_headphone_mode {
                                            self.state.audio_headphone_mode = false;
                                            changed_audio = true;
                                        }
                                        if widgets::vane_chip_button(ui, win_ctx, "Reset", false, p).clicked() {
                                            self.state.audio_surround_mask = 0x3F;
                                            self.state.audio_spatial_width = 100;
                                            self.state.audio_stage_depth = 55;
                                            self.state.audio_lr_balance = 0;
                                            self.state.audio_headphone_mode = true;
                                            changed_audio = true;
                                        }
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Stage Depth: {}%", self.state.audio_stage_depth)).size(11.6));
                                        let mut sd = self.state.audio_stage_depth as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_depth"), &mut sd, 0.0..=100.0, 120.0, p) {
                                            self.state.audio_stage_depth = sd.round().clamp(0.0, 100.0) as u16;
                                            changed_audio = true;
                                        }
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("L/R Balance: {:+}", self.state.audio_lr_balance)).size(11.6));
                                        let mut bal = self.state.audio_lr_balance as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_bal"), &mut bal, -100.0..=100.0, 110.0, p) {
                                            self.state.audio_lr_balance = bal.round().clamp(-100.0, 100.0) as i8;
                                            changed_audio = true;
                                        }
                                    });
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(format!("Subwoofer Bass: {:+} dB", self.state.audio_sub_bass)).size(11.6));
                                        let mut sb = self.state.audio_sub_bass as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_sub"), &mut sb, -12.0..=12.0, 115.0, p) {
                                            self.state.audio_sub_bass = sb.round().clamp(-12.0, 12.0) as i8;
                                            changed_audio = true;
                                        }
                                        ui.add_space(8.0);
                                        ui.label(egui::RichText::new(format!("Tweeter Air: {:+} dB", self.state.audio_tweeter_air)).size(11.6));
                                        let mut tw = self.state.audio_tweeter_air as f32;
                                        if widgets::apple_slider(ui, win_ctx, egui::Id::new("set_ac_tw"), &mut tw, -12.0..=12.0, 110.0, p) {
                                            self.state.audio_tweeter_air = tw.round().clamp(-12.0, 12.0) as i8;
                                            changed_audio = true;
                                        }
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                        for mode in AudioSpatialMode::ALL {
                                            let is_cur = self.state.audio_spatial_mode == mode;
                                            if widgets::audio_mode_chip(ui, win_ctx, mode, is_cur, false, p).clicked() {
                                                self.state.audio_spatial_mode = mode;
                                                if let Some(preset) = mode.preset_eq_bands() {
                                                    self.state.audio_eq_bands = preset;
                                                }
                                                changed_audio = true;
                                            }
                                        }
                                    });
                                    ui.add_space(8.0);
                                    ui.label(egui::RichText::new("10-Band Graphic EQ (-12 dB to +12 dB)").size(11.5).color(p.ink_muted));
                                    let band_labels = ["32", "64", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        for (idx, lbl) in band_labels.iter().enumerate() {
                                            ui.vertical(|ui| {
                                                let mut val = self.state.audio_eq_bands[idx];
                                                if ui.add(egui::Slider::new(&mut val, -12.0..=12.0).vertical().show_value(false)).changed() {
                                                    self.state.audio_eq_bands[idx] = val;
                                                    self.state.audio_spatial_mode = AudioSpatialMode::Custom;
                                                    changed_audio = true;
                                                }
                                                ui.label(egui::RichText::new(*lbl).size(9.5).color(p.ink_muted));
                                            });
                                        }
                                    });
                                    if changed_audio {
                                        self.sync_sonic_all();
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.label(
                                        egui::RichText::new("Protected Media (DRM)").strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Automatically allows Widevine / PlayReady streaming on Netflix, Spotify, Disney+, Prime Video, and Twitch.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    let mut drm = self.state.enable_drm;
                                    if ui
                                        .checkbox(
                                            &mut drm,
                                            "Allow DRM & protected streaming playback (restart to apply)",
                                        )
                                        .changed()
                                    {
                                        toggle_drm = true;
                                    }
                                });
                            }

                            if show_sec(
                                SettingsSection::Downloads,
                                "downloads folder path location save files",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(
                                    egui::RichText::new("Downloads")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Download Location").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Leave blank to use your system Downloads folder.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        ui.add_sized(
                                            [300.0, 28.0],
                                            egui::TextEdit::singleline(&mut self.download_dir_input)
                                                .hint_text("System Downloads folder"),
                                        );
                                        if ui.button("Apply").clicked() {
                                            apply_dl_dir = true;
                                        }
                                        if ui.button("Default").clicked() {
                                            reset_dl_dir = true;
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} download item(s) recorded.",
                                            self.state.downloads.len()
                                        ))
                                        .size(12.5)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    let mut ask_dl = self.state.ask_download_location;
                                    if ui
                                        .checkbox(&mut ask_dl, "Ask where to save each file")
                                        .changed()
                                    {
                                        self.state.ask_download_location = ask_dl;
                                        self.engine.set_ask_download_location(ask_dl);
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if ui.button("Open Downloads Panel").clicked() {
                                            open_dl_panel = true;
                                        }
                                        if ui.button("Open Downloads Tab").clicked() {
                                            open_dl_tab = true;
                                        }
                                        if ui.button("Open in Explorer").clicked() {
                                            let dir = effective_download_dir(&self.state.download_dir);
                                            open_directory_in_explorer(&dir);
                                        }
                                    });
                                });
                            }

                            if show_sec(
                                SettingsSection::Tabs,
                                "tabs performance sleep idle suspend memory split ratio reset zoom vengine vrenderm migration native webview",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                ui.label(
                                    egui::RichText::new("Tabs & Performance")
                                        .size(19.0)
                                        .strong()
                                        .color(p.ink),
                                );
                                ui.add_space(12.0);
                                let native_cnt = self.native_tab_count();
                                let compat_cnt = self
                                    .state
                                    .tabs
                                    .iter()
                                    .filter(|t| !is_vane_url(&t.url) && !self.should_render_native(t.id, &t.url))
                                    .count();
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Browser Engine Backend").strong());
                                    ui.label(
                                        egui::RichText::new(
                                            "Stable (WebView2) delivers full Chrome Web Store extensions, native hardware Picture-in-Picture, 4K DRM, and crisp native DPI. Experimental vEngine (CEF 158 + VaneSDK v0.5.0) stays preserved and opt-in while stabilizing.",
                                        )
                                        .size(11.8)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    let cur_be = match self.state.engine_backend {
                                        VEngineBackend::WebView2 => 0,
                                        VEngineBackend::ChromiumCef => 1,
                                    };
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_engine_backend"),
                                        &["Stable (WebView2)", "Experimental vEngine (CEF + SDK)"],
                                        cur_be,
                                        p,
                                    ) {
                                        self.state.engine_backend = VEngineBackend::ALL[pick];
                                        self.tab_force_native.clear();
                                        self.tab_force_compat.clear();
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                        root_dirty = true;
                                        feedback_msg = Some(
                                            "Restart Vane to switch engine backend".to_string(),
                                        );
                                    }
                                    if self.state.engine_backend == VEngineBackend::ChromiumCef {
                                        ui.add_space(8.0);
                                        let cur_vm = match self.state.vengine_render_mode {
                                            VEngineRenderMode::HybridMigration => 0,
                                            VEngineRenderMode::NativeFirst => 1,
                                            VEngineRenderMode::StandaloneVRenderM => 2,
                                        };
                                        if let Some(pick) = widgets::apple_segmented(
                                            ui,
                                            win_ctx,
                                            egui::Id::new("seg_vengine_mode"),
                                            &["CEF OSR (Recommended)", "CEF + DRM Auto", "Pure CEF Only"],
                                            cur_vm,
                                            p,
                                        ) {
                                            self.state.vengine_render_mode = VEngineRenderMode::ALL[pick];
                                            self.tab_force_native.clear();
                                            self.tab_force_compat.clear();
                                            self.refresh_open_internal_tabs();
                                            self.persist();
                                            root_dirty = true;
                                            feedback_msg = Some(format!(
                                                "Render mode: {}",
                                                self.state.vengine_render_mode.label()
                                            ));
                                        }
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "Active web tabs: {native_cnt} vEngine CEF OSR · {compat_cnt} DRM Host"
                                            ))
                                            .size(11.2)
                                            .color(p.ink_muted),
                                        );
                                    } else {
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(
                                                "Active: Stable WebView2 · VaneShield 3-layer YouTube adblock + Vane Veil active",
                                            )
                                            .size(11.2)
                                            .color(p.ink_muted),
                                        );
                                    }
                                    if let Some(ref err) = self.cef_init_error {
                                        ui.label(
                                            egui::RichText::new(format!("CEF init notice: {err}"))
                                                .size(10.8)
                                                .color(p.error),
                                        );
                                    }
                                });
                                card(ui, &mut |ui| {
                                    let sleeping_cnt = self.state.tabs.iter().filter(|t| t.suspended).count();
                                    ui.label(
                                        egui::RichText::new("Idle Tab Auto-Sleep").strong(),
                                    );
                                    ui.label(
                                        egui::RichText::new(
                                            "Unloads inactive background tabs to reduce RAM usage.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    let cur_idle = match self.state.idle_suspend_secs {
                                        60 => 0,
                                        300 => 1,
                                        900 => 2,
                                        1800 => 3,
                                        _ => 4,
                                    };
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_idle_sleep"),
                                        &["1 min", "5 min", "15 min", "30 min", "Never"],
                                        cur_idle,
                                        p,
                                    ) {
                                        let secs = match pick {
                                            0 => 60,
                                            1 => 300,
                                            2 => 900,
                                            3 => 1800,
                                            _ => 0,
                                        };
                                        set_idle_secs = Some(secs);
                                        root_dirty = true;
                                        feedback_msg = Some(if secs == 0 {
                                            "Idle auto-sleep set to Never".to_string()
                                        } else {
                                            format!("Idle auto-sleep set to {} min", secs / 60)
                                        });
                                    }
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Sleeping tabs: {sleeping_cnt} · Smart Tab Memory: {}",
                                            if self.state.enable_smart_memory { "On (keeps warm tabs)" } else { "Off (strict)" }
                                        ))
                                        .size(11.2)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if widgets::apple_button(ui, win_ctx, "Sleep Idle Tabs Now", p).clicked() {
                                            sleep_now = true;
                                            root_dirty = true;
                                        }
                                        if widgets::apple_button(ui, win_ctx, "Auto-Group by Site", p).clicked() {
                                            let n = self.auto_group_tabs_by_domain();
                                            root_dirty = true;
                                            feedback_msg = Some(if n > 0 {
                                                format!("Grouped {n} tab(s)")
                                            } else {
                                                "No ungrouped web tabs matched".to_string()
                                            });
                                        }
                                    });
                                    ui.add_space(6.0);
                                    let mut ag = self.state.auto_group_on_open;
                                    if ui
                                        .checkbox(&mut ag, "Auto-group tabs by rule on open (Media, Dev, Social, Workspace)")
                                        .changed()
                                    {
                                        self.state.auto_group_on_open = ag;
                                        let n = if ag {
                                            self.apply_auto_group_rules_to_all_tabs()
                                        } else {
                                            0
                                        };
                                        self.persist();
                                        root_dirty = true;
                                        feedback_msg = Some(if ag {
                                            format!("Auto-group enabled · grouped {n} tab(s)")
                                        } else {
                                            "Auto-group on open disabled".to_string()
                                        });
                                    }
                                });
                                card(ui, &mut |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Auto-recover unresponsive tabs").strong());
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let mut ar = self.state.auto_recover_tabs;
                                            if safari_toggle(ui, win_ctx, egui::Id::new("tg_auto_recover"), &mut ar, p) {
                                                self.state.auto_recover_tabs = ar;
                                                self.last_recovery_check = Instant::now();
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                                root_dirty = true;
                                                feedback_msg = Some(format!(
                                                    "Auto-recover watchdog {}",
                                                    if ar { "enabled" } else { "disabled" }
                                                ));
                                            }
                                        });
                                    });
                                    ui.label(
                                        egui::RichText::new(
                                            "Watchdog checks active web tabs every 5s and recovers stalled or errored pages.",
                                        )
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Periodic Auto-Refresh").strong());
                                    ui.label(egui::RichText::new("Automatically reloads the active web tab on a schedule.").size(11.8).color(p.ink_muted));
                                    ui.add_space(6.0);
                                    let cur_ar = match self.state.auto_refresh_secs {
                                        30 => 1,
                                        60 => 2,
                                        300 => 3,
                                        900 => 4,
                                        _ => 0,
                                    };
                                    if let Some(pick) = widgets::apple_segmented(
                                        ui,
                                        win_ctx,
                                        egui::Id::new("seg_auto_refresh"),
                                        &["Off", "30s", "1m", "5m", "15m"],
                                        cur_ar,
                                        p,
                                    ) {
                                        self.state.auto_refresh_secs = match pick {
                                            1 => 30,
                                            2 => 60,
                                            3 => 300,
                                            4 => 900,
                                            _ => 0,
                                        };
                                        self.last_auto_refresh = Instant::now();
                                        self.persist();
                                        root_dirty = true;
                                        feedback_msg = Some(if self.state.auto_refresh_secs == 0 {
                                            "Periodic auto-refresh Off".to_string()
                                        } else {
                                            format!("Auto-refresh every {}s", self.state.auto_refresh_secs)
                                        });
                                    }
                                    ui.add_space(4.0);
                                    let ar_status = if self.state.auto_refresh_secs == 0 {
                                        "Status: Off".to_string()
                                    } else if is_vane_url(&cur_url)
                                        || self.tab_media.get(&focused_id).is_some_and(|m| m.playing || m.active)
                                    {
                                        "Status: Paused on internal or active media tab".to_string()
                                    } else {
                                        let rem = self
                                            .state
                                            .auto_refresh_secs
                                            .saturating_sub(self.last_auto_refresh.elapsed().as_secs());
                                        win_ctx.request_repaint_after(Duration::from_secs(1));
                                        format!("Status: Next refresh in {rem}s")
                                    };
                                    ui.label(egui::RichText::new(ar_status).size(11.2).color(p.ink_muted));
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Split View").strong());
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Current divider split: {:.0}% / {:.0}% · {}",
                                            self.state.split_ratio * 100.0,
                                            (1.0 - self.state.split_ratio) * 100.0,
                                            if self.state.split_view.enabled { "Active" } else { "Single pane" }
                                        ))
                                        .size(12.0)
                                        .color(p.ink_muted),
                                    );
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if widgets::apple_button(ui, win_ctx, "Reset Split to 50 / 50", p).clicked() {
                                            reset_split_ratio = true;
                                            root_dirty = true;
                                            feedback_msg = Some("Split divider reset to 50% / 50%".to_string());
                                        }
                                        let sp_lbl = if self.state.split_view.enabled {
                                            "Close Split View"
                                        } else {
                                            "Toggle Split View"
                                        };
                                        if widgets::apple_button(ui, win_ctx, sp_lbl, p).clicked() {
                                            toggle_split_now = true;
                                            root_dirty = true;
                                            feedback_msg = Some(if self.state.split_view.enabled {
                                                "Closed Split View".to_string()
                                            } else {
                                                "Opened Split View".to_string()
                                            });
                                        }
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Master Feature Toggles").strong());
                                    ui.label(egui::RichText::new("Turn built-in Vane features on or off immediately.").size(11.6).color(p.ink_muted));
                                    ui.add_space(6.0);
                                    for (id_key, label, val) in [
                                        ("vane_ai", "Vane AI Assistant & Circle-to-Search", self.state.enable_vane_ai),
                                        ("vane_acoustics", "Vane Acoustics DSP & Visualizer", self.state.enable_vane_acoustics),
                                        ("tab_previews", "Tab Hover Previews & Thumbnails", self.state.enable_tab_previews),
                                        ("privacy_report", "Start Page Privacy Dashboard", self.state.enable_privacy_report),
                                        ("universal_search", "Vane Command (Ctrl+Space)", self.state.enable_universal_search),
                                        ("smart_memory", "Smart Tab Memory (keep warm tabs in RAM)", self.state.enable_smart_memory),
                                        ("pdf_studio", "Vane PDF Studio", self.state.pdf_studio_enabled),
                                    ] {
                                        let mut cur = val;
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(label).size(12.2).color(p.ink));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                if safari_toggle(ui, win_ctx, egui::Id::new(("m_feat", id_key)), &mut cur, p) {
                                                    match id_key {
                                                        "vane_ai" => {
                                                            self.state.enable_vane_ai = cur;
                                                            if !cur { self.ai_island_open = false; self.ai_bar_open = false; self.state.ai_panel_open = false; }
                                                        }
                                                        "vane_acoustics" => {
                                                            self.state.enable_vane_acoustics = cur;
                                                            if !cur { self.acoustics_popover_open = false; self.audio_panel_open = false; }
                                                        }
                                                        "tab_previews" => {
                                                            self.state.enable_tab_previews = cur;
                                                            if !cur { self.hover_preview = None; }
                                                        }
                                                        "privacy_report" => self.state.enable_privacy_report = cur,
                                                        "universal_search" => {
                                                            self.state.enable_universal_search = cur;
                                                            if !cur { self.quick_search_open = false; }
                                                        }
                                                        "smart_memory" => self.state.enable_smart_memory = cur,
                                                        "pdf_studio" => self.state.pdf_studio_enabled = cur,
                                                        _ => {}
                                                    }
                                                    self.refresh_open_internal_tabs();
                                                    self.persist();
                                                    root_dirty = true;
                                                    feedback_msg = Some(format!(
                                                        "{} turned {}",
                                                        label,
                                                        if cur { "On" } else { "Off" }
                                                    ));
                                                }
                                            });
                                        });
                                    }
                                });
                            }

                            if show_sec(
                                SettingsSection::Extensions,
                                "extensions plugins chrome mv3 mv2 rescan developer mode",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                // Top bar matching vane://extensions
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new("Extensions").size(19.0).strong().color(p.ink));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let mut dev = self.state.ext_developer_mode;
                                        if safari_toggle(ui, win_ctx, egui::Id::new("set_ext_dev"), &mut dev, p) {
                                            self.state.ext_developer_mode = dev;
                                            self.refresh_open_internal_tabs();
                                            self.persist();
                                        }
                                        ui.label(egui::RichText::new("Developer mode").size(12.0).color(p.ink));
                                    });
                                });
                                ui.add_space(8.0);
                                // Search pill + Developer action pill row
                                ui.horizontal(|ui| {
                                    let sw = (ui.available_width() - 285.0).max(140.0);
                                    widgets::apple_text_input(ui, win_ctx, egui::Id::new("set_ext_srch_in"), &mut self.settings_ext_search, "Search extensions...", sw, 30.0, p);
                                    if widgets::apple_button(ui, win_ctx, "Rescan", p).clicked() {
                                        do_rescan = true;
                                    }
                                    if widgets::apple_button(ui, win_ctx, "Full Page", p).clicked() {
                                        open_ext_tab = true;
                                    }
                                    if widgets::apple_primary_button(ui, win_ctx, "Update", p).clicked() {
                                        let ver = self.ublock_extension_index().map(|i| self.extensions[i].manifest.version.clone()).unwrap_or_else(|| "0.0.0".to_string());
                                        self.adblock_checker.check_with_auto(ver, true, self.extensions_dir.clone());
                                        self.push_ext_progress("working", 18, "Checking extensions & official uBOL-home...");
                                    }
                                });
                                if !self.ext_progress_state.is_empty() {
                                    ui.add_space(6.0);
                                    let is_err = self.ext_progress_state == "error";
                                    let is_done = self.ext_progress_state == "done";
                                    card(ui, &mut |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(&self.ext_progress_msg).size(11.6).color(if is_err { p.error } else { p.ink }));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                let lbl = if is_done { "Done".to_string() } else if is_err { "Error".to_string() } else { format!("{}%", self.ext_progress_pct) };
                                                ui.label(egui::RichText::new(lbl).size(11.0).strong().color(if is_err { p.error } else { p.accent }));
                                            });
                                        });
                                        let bw = ui.available_width();
                                        let (tr, _) = ui.allocate_exact_size(egui::vec2(bw, 5.0), egui::Sense::hover());
                                        ui.painter().rect_filled(tr, 2.5, p.border);
                                        let frac = (self.ext_progress_pct as f32 / 100.0).clamp(0.08, 1.0);
                                        ui.painter().rect_filled(egui::Rect::from_min_size(tr.min, egui::vec2(bw * frac, 5.0)), 2.5, if is_err { p.error } else if is_done { p.shield_green } else { p.accent });
                                    });
                                }
                                ui.add_space(8.0);
                                card(ui, &mut |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new("Install from Chrome Web Store").strong());
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let mut pnew = self.state.ext_pin_new_to_toolbar;
                                            if safari_toggle(ui, win_ctx, egui::Id::new("set_ext_pnew"), &mut pnew, p) {
                                                self.state.ext_pin_new_to_toolbar = pnew;
                                                self.refresh_open_internal_tabs();
                                                self.persist();
                                            }
                                            ui.add_space(8.0);
                                            ui.label(egui::RichText::new("Pin new to Toolbar").size(11.6).color(p.ink_muted));
                                        });
                                    });
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        let w = (ui.available_width() - 186.0).max(160.0);
                                        widgets::apple_text_input(ui, win_ctx, egui::Id::new("set_cws_url_in"), &mut self.cws_install_input, "https://chromewebstore.google.com/detail/... or ID", w, 30.0, p);
                                        if widgets::vane_accent_pill_button(ui, win_ctx, "Install", true, p).clicked() {
                                            let q = self.cws_install_input.trim().to_string();
                                            match self.cws_installer.install_with_review(&q, None) {
                                                Ok(_) => {
                                                    self.cws_install_input.clear();
                                                    self.set_notice("Fetching extension manifest for permission review...", false);
                                                }
                                                Err(e) => self.set_notice(e, true),
                                            }
                                        }
                                        if widgets::vane_chip_button(ui, win_ctx, "Web Store", false, p).clicked() {
                                            let id = self.open_new_tab("https://chromewebstore.google.com/", true);
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                        }
                                    });
                                });
                                if let Some(pending) = self.pending_ext_approval.clone() {
                                    let risk = pending.risk_level.as_deref().unwrap_or("moderate");
                                    let rcol = match risk {
                                        "high" => p.error,
                                        "low" => p.shield_green,
                                        _ => p.warning,
                                    };
                                    let mut approve = false;
                                    let mut cancel = false;
                                    card(ui, &mut |ui| {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(format!("Permission Review · {}", pending.display_name)).size(13.5).strong().color(p.ink));
                                            ui.label(egui::RichText::new(format!("v{}", pending.version.as_deref().unwrap_or("?"))).size(11.0).color(p.ink_muted));
                                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                ui.label(egui::RichText::new(risk.to_ascii_uppercase()).size(10.0).strong().color(rcol));
                                            });
                                        });
                                        ui.add_space(4.0);
                                        ui.label(egui::RichText::new(pending.risk_summary.as_deref().unwrap_or("Review requested permissions before installing.")).size(11.5).color(p.ink_muted));
                                        if !pending.permissions.is_empty() {
                                            ui.add_space(4.0);
                                            ui.label(egui::RichText::new(format!("Requested: {}", pending.permissions.join(", "))).size(11.0).color(p.ink));
                                        }
                                        ui.add_space(8.0);
                                        ui.horizontal(|ui| {
                                            if widgets::apple_primary_button(ui, win_ctx, "Confirm & Install", p).clicked() {
                                                approve = true;
                                            }
                                            if widgets::vane_chip_button(ui, win_ctx, "Cancel & Discard", false, p).clicked() {
                                                cancel = true;
                                            }
                                        });
                                    });
                                    ui.add_space(8.0);
                                    if approve {
                                        if let (Some(staged), Some(folder)) = (pending.staged_dir.as_ref(), pending.target_dir_name.as_deref()) {
                                            match finalize_staged_extension(&self.extensions_dir, staged, folder) {
                                                Ok(()) => {
                                                    self.rescan_extensions();
                                                    self.engine.invalidate_extension_contexts();
                                                    self.engine.sync_extensions(&self.extensions);
                                                    self.extensions_dirty = true;
                                                    self.push_ext_progress("done", 100, &format!("{} installed.", pending.display_name));
                                                    self.set_notice(format!("{} installed after permission review.", pending.display_name), false);
                                                }
                                                Err(e) => self.set_notice(e, true),
                                            }
                                        }
                                        self.pending_ext_approval = None;
                                    } else if cancel {
                                        if let Some(staged) = pending.staged_dir.as_ref() {
                                            discard_staged_extension(staged);
                                        }
                                        self.push_ext_progress("done", 0, "Install cancelled.");
                                        self.set_notice("Extension install cancelled and discarded.", false);
                                        self.pending_ext_approval = None;
                                    }
                                }
                                if self.extensions_dirty {
                                    if widgets::vane_accent_pill_button(ui, win_ctx, "Reload Active Tab to Apply", true, p).clicked() {
                                        do_reload = true;
                                    }
                                    ui.add_space(8.0);
                                }
                                let eq = self.settings_ext_search.trim().to_ascii_lowercase();
                                let filtered: Vec<usize> = self.extensions.iter().enumerate()
                                    .filter(|(_, e)| eq.is_empty() || e.manifest.name.to_ascii_lowercase().contains(&eq) || e.manifest.description.to_ascii_lowercase().contains(&eq) || e.id.to_ascii_lowercase().contains(&eq))
                                    .map(|(i, _)| i)
                                    .collect();
                                if filtered.is_empty() {
                                    card(ui, &mut |ui| {
                                        ui.label(egui::RichText::new("No matching extensions installed.").color(p.ink_muted));
                                    });
                                } else {
                                    let mut pin_toggle_id: Option<String> = None;
                                    let mut rm_ext_id: Option<String> = None;
                                    let mut site_toggle: Option<(String, String, String, bool)> = None;
                                    let mut open_ubol = false;
                                    for idx in filtered {
                                        let ext = &self.extensions[idx];
                                        if !self.ext_icon_textures.contains_key(&ext.id) {
                                            if let Some(ip) = ext.icon_path() {
                                                if let Some(tex) = decode_ext_icon_texture(win_ctx, &ext.id, &ip) {
                                                    self.ext_icon_textures.insert(ext.id.clone(), tex);
                                                }
                                            }
                                        }
                                        let is_ubol = ext.id.to_ascii_lowercase().contains("ublock") || ext.manifest.name.to_ascii_lowercase().contains("ublock");
                                        let is_pinned = self.state.pinned_extension_ids.iter().any(|x| x.eq_ignore_ascii_case(&ext.id));
                                        let desc = if ext.manifest.description.trim().is_empty() { "Chrome-compatible extension in Vane." } else { ext.manifest.description.trim() };
                                        let icon_tex = self.ext_icon_textures.get(&ext.id);
                                        card(ui, &mut |ui| {
                                            ui.horizontal(|ui| {
                                                let (ir, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::hover());
                                                if let Some(tex) = icon_tex {
                                                    ui.painter().image(tex.id(), ir, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
                                                } else {
                                                    ui.painter().rect_filled(ir, 9.0, p.accent_soft);
                                                    let ch = ext.manifest.name.chars().next().unwrap_or('E').to_ascii_uppercase().to_string();
                                                    ui.painter().text(ir.center(), egui::Align2::CENTER_CENTER, ch, egui::FontId::proportional(15.0), p.accent);
                                                }
                                                ui.add_space(4.0);
                                                let audit = ext.audit_permissions();
                                                ui.vertical(|ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(egui::RichText::new(&ext.manifest.name).size(13.5).strong().color(p.ink));
                                                        ui.add_space(4.0);
                                                        ui.label(egui::RichText::new(format!("v{}", ext.manifest.version)).size(11.0).color(p.ink_muted));
                                                        let rcol = match audit.risk {
                                                            vane_core::ExtensionRiskLevel::High => p.error,
                                                            vane_core::ExtensionRiskLevel::Moderate => p.warning,
                                                            vane_core::ExtensionRiskLevel::Low => p.shield_green,
                                                        };
                                                        ui.label(egui::RichText::new(audit.risk.label()).size(10.0).strong().color(rcol)).on_hover_text(&audit.summary);
                                                    });
                                                    ui.label(egui::RichText::new(truncate_chars(desc, 96)).size(11.6).color(p.ink_muted));
                                                    if self.state.ext_developer_mode {
                                                        let did = ext.cws_id().unwrap_or_else(|| ext.id.clone());
                                                        ui.label(egui::RichText::new(format!("ID: {did} · MV{}", ext.manifest.manifest_version)).size(10.6).color(p.ink_muted));
                                                    }
                                                });
                                            });
                                            ui.add_space(6.0);
                                            ui.horizontal(|ui| {
                                                if is_ubol && widgets::vane_chip_button(ui, win_ctx, "Dashboard", false, p).clicked() {
                                                    open_ubol = true;
                                                }
                                                let active_host = host_short(&cur_url).to_ascii_lowercase();
                                                let is_web_host = !active_host.is_empty() && !is_vane_url(&cur_url) && active_host != "about";
                                                if is_web_host {
                                                    let blocked = self.state.ext_blocked_sites.get(&ext.id).is_some_and(|v| v.contains(&active_host));
                                                    let h_lbl = if blocked {
                                                        format!("Blocked on {active_host}")
                                                    } else {
                                                        format!("Allow on {active_host}")
                                                    };
                                                    if widgets::vane_chip_button(ui, win_ctx, &h_lbl, !blocked, p).clicked() {
                                                        site_toggle = Some((ext.id.clone(), ext.manifest.name.clone(), active_host.clone(), blocked));
                                                    }
                                                }
                                                if widgets::vane_chip_button(ui, win_ctx, "Remove", false, p).clicked() {
                                                    rm_ext_id = Some(ext.id.clone());
                                                }
                                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                    let mut en = ext.enabled;
                                                    if safari_toggle(ui, win_ctx, egui::Id::new(("s_ext_sw", &ext.id)), &mut en, p) {
                                                        toggle_ext_id = Some(ext.id.clone());
                                                    }
                                                    if widgets::vane_chip_button(ui, win_ctx, if is_pinned { "Unpin" } else { "Pin" }, is_pinned, p).clicked() {
                                                        pin_toggle_id = Some(ext.id.clone());
                                                    }
                                                });
                                            });
                                        });
                                    }
                                    if let Some((eid, ename, ahost, was_blocked)) = site_toggle {
                                        let list = self.state.ext_blocked_sites.entry(eid).or_default();
                                        if was_blocked {
                                            list.retain(|x| x != &ahost);
                                        } else if !list.contains(&ahost) {
                                            list.push(ahost.clone());
                                        }
                                        self.persist();
                                        self.set_notice(format!("Updated {ename} site access for {ahost}."), false);
                                    }
                                    if let Some(pid) = pin_toggle_id {
                                        if let Some(pos) = self.state.pinned_extension_ids.iter().position(|x| x.eq_ignore_ascii_case(&pid)) {
                                            self.state.pinned_extension_ids.remove(pos);
                                        } else {
                                            self.state.pinned_extension_ids.push(pid);
                                        }
                                        self.refresh_open_internal_tabs();
                                        self.persist();
                                    }
                                    if let Some(rid) = rm_ext_id {
                                        self.uninstall_extension_clean(&rid);
                                    }
                                    if open_ubol {
                                        if let Some(u) = self.engine.discover_ubol_dashboard_url() {
                                            let id = self.open_new_tab(&u, true);
                                            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                        } else {
                                            self.set_notice("Visit any webpage first to wake uBlock Origin Lite.", false);
                                        }
                                    }
                                }
                            }

                            if show_sec(
                                SettingsSection::About,
                                "about vane version koiwaumare github webview2 chromium shortcuts devtools",
                            ) {
                                if searching {
                                    ui.add_space(6.0);
                                }
                                card(ui, &mut |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.add_space(8.0);
                                        let (lr, _) = ui.allocate_exact_size(egui::vec2(76.0, 76.0), egui::Sense::hover());
                                        icons::paint_vane_logo(ui.painter(), lr.center(), 76.0, p);
                                        ui.add_space(10.0);
                                        ui.label(egui::RichText::new("Vane Browser").size(22.0).strong().color(p.ink));
                                        ui.add_space(4.0);
                                        let pill = egui::Rect::from_center_size(
                                            ui.cursor().min + egui::vec2(ui.available_width() * 0.5, 11.0),
                                            egui::vec2(238.0, 22.0),
                                        );
                                        ui.painter().rect_filled(pill, 11.0, p.accent_soft);
                                        ui.painter().text(
                                            pill.center(),
                                            egui::Align2::CENTER_CENTER,
                                            "Version 1.6.11 · Made by koiwaumare",
                                            egui::FontId::proportional(11.5),
                                            p.accent,
                                        );
                                        ui.add_space(28.0);
                                        ui.label(
                                            egui::RichText::new(
                                                "A calm, fast, privacy-first desktop browser crafted in Rust.\nVaneOS → vEngine 158 (D3D11 GPU OSR) → VaneSDK v0.5.0 (VaneShield + vJS) → vModulo.",
                                            )
                                            .size(12.2)
                                            .color(p.ink_muted),
                                        );
                                        ui.add_space(12.0);
                                        ui.horizontal(|ui| {
                                            ui.add_space(((ui.available_width() - 372.0) * 0.5).max(0.0));
                                            if widgets::apple_primary_button(ui, win_ctx, "GitHub · koiwaumare/vane", p).clicked() {
                                                let id = self.open_new_tab("https://github.com/koiwaumare/vane", true);
                                                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                                close_win = true;
                                            }
                                            if widgets::apple_button(ui, win_ctx, "Runtime Inspector", p).clicked() {
                                                let id = self.open_new_tab("vane://inspector", true);
                                                self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                                                close_win = true;
                                            }
                                            if widgets::apple_button(ui, win_ctx, "DevTools (F12)", p).clicked() {
                                                open_devtools = true;
                                            }
                                        });
                                        ui.add_space(8.0);
                                    });
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Built-In Vane Suite").strong());
                                    ui.add_space(4.0);
                                    for (name, desc) in [
                                        ("vEngine Runtime", format!("VaneOS · vEngine 1.6.19 · {} · VaneSDK v0.5.0", if self.state.engine_backend == VEngineBackend::ChromiumCef { "Experimental CEF 158 OSR" } else { "Stable WebView2" })),
                                        ("Vane Acoustics", "10-band EQ, 400% boost, Spatial Audio width & room ambience".to_string()),
                                        ("Vane Notes", "Apple Notes-style 3-pane rich note taker with checklists, folders & auto-save".to_string()),
                                        ("Vane PDF Studio", "Read, annotate, sign, redact & export multi-page PDF documents".to_string()),
                                        ("Vane Vault", "Windows DPAPI-encrypted 2FA TOTP Authenticator, Passwords & Wallet".to_string()),
                                        ("Vane Command", "Natural-language calculator, unit & live currency launcher (Ctrl+Space)".to_string()),
                                        ("Vane Shield", "Built-in tracker defense + official uBlock Origin Lite via Chrome Web Store".to_string()),
                                    ] {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(name).strong().size(11.8).color(p.ink));
                                            ui.label(egui::RichText::new(format!("— {desc}")).size(11.5).color(p.ink_muted));
                                        });
                                    }
                                    ui.add_space(6.0);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Open tabs: {} · Favorites: {} · History: {} · Downloads: {}",
                                            self.state.tabs.len(),
                                            self.state.bookmarks.len(),
                                            self.state.history.len(),
                                            self.state.downloads.len()
                                        ))
                                        .size(11.2)
                                        .color(p.ink_muted),
                                    );
                                });
                                card(ui, &mut |ui| {
                                    ui.label(egui::RichText::new("Keyboard Shortcuts").strong());
                                    ui.add_space(6.0);
                                    for (key, desc) in [
                                        ("Ctrl+Space", "Vane Command universal & contextual search"),
                                        ("Ctrl+S", "Show / hide sidebar"),
                                        ("Ctrl+K / Ctrl+L", "Focus floating / sidebar address bar"),
                                        ("Ctrl+T / Ctrl+W", "New tab / Close tab"),
                                        ("Ctrl+H / Ctrl+J", "History / Downloads popover"),
                                        ("Ctrl+,", "Settings window"),
                                        ("Ctrl+Shift+E", "Extensions popover"),
                                        ("Ctrl+\\", "Toggle Split View"),
                                        ("F12", "Docked vEngine DevTools"),
                                    ] {
                                        ui.horizontal(|ui| {
                                            ui.label(egui::RichText::new(key).monospace().color(p.accent));
                                            ui.label(egui::RichText::new(desc).size(12.2).color(p.ink_muted));
                                        });
                                    }
                                });
                            }
                        });
                    });
                });
        });

        if close_win {
            self.settings_window_open = false;
        }
        if open_in_tab {
            self.settings_window_open = false;
            self.open_or_focus_internal_tab("vane://settings", frame);
        }
        if let Some(m) = set_mode {
            self.set_theme(ctx, m);
        }
        if let Some(a) = set_accent {
            self.set_accent(ctx, a);
        }
        if let Some(eng) = set_engine {
            self.state.search_engine = eng;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if let Some(dns) = set_dns {
            self.state.dns_provider = dns;
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some((
                format!("Encrypted DNS set to {}. Restart Vane to apply.", dns.label()),
                false,
            ));
        }
        if apply_proxy {
            self.state.proxy_url = self.proxy_input.trim().to_string();
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some((
                if self.state.proxy_url.is_empty() {
                    "Proxy cleared. Restart Vane to apply.".to_string()
                } else {
                    format!(
                        "Proxy set to {}. Restart Vane to apply.",
                        self.state.proxy_url
                    )
                },
                false,
            ));
        }
        if clear_proxy {
            self.proxy_input.clear();
            self.state.proxy_url.clear();
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some(("Proxy cleared. Restart Vane to apply.".to_string(), false));
        }
        if toggle_dnt {
            self.state.send_dnt = !self.state.send_dnt;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if toggle_cookies {
            self.state.block_third_party_cookies = !self.state.block_third_party_cookies;
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some((
                "Cookie policy updated. Restart Vane to apply.".to_string(),
                false,
            ));
        }
        if toggle_drm {
            self.state.enable_drm = !self.state.enable_drm;
            self.refresh_open_internal_tabs();
            self.persist();
            self.notice = Some((
                "DRM setting updated. Restart Vane to apply.".to_string(),
                false,
            ));
        }
        if toggle_media_pill {
            self.state.show_media_pill = !self.state.show_media_pill;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if open_private {
            self.settings_window_open = false;
            let id = self.open_new_tab_with_privacy("vane://newtab", true, true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        }
        if clear_cache {
            match self.engine.clear_browsing_data() {
                Ok(()) => {
                    self.notice = Some(("Cleared vEngine cache and cookies.".to_string(), false));
                }
                Err(e) => self.notice = Some((e, true)),
            }
        }
        if let Some(mode) = set_startup {
            self.state.startup_mode = mode;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if toggle_pins {
            self.state.show_newtab_pins = !self.state.show_newtab_pins;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if toggle_recent {
            self.state.show_newtab_recent = !self.state.show_newtab_recent;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if toggle_sidebar {
            self.state.sidebar_open = !self.state.sidebar_open;
            self.persist();
        }
        if sidebar_w_changed {
            self.persist();
        }
        if apply_dl_dir {
            self.state.download_dir = self.download_dir_input.trim().to_string();
            self.engine
                .set_download_dir(effective_download_dir(&self.state.download_dir));
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if reset_dl_dir {
            self.download_dir_input.clear();
            self.state.download_dir.clear();
            self.engine
                .set_download_dir(effective_download_dir(&self.state.download_dir));
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if open_dl_panel {
            self.settings_window_open = false;
            self.toggle_downloads_popover();
        }
        if open_dl_tab {
            self.settings_window_open = false;
            self.open_or_focus_internal_tab("vane://downloads", frame);
        }
        if clear_hist {
            self.state.history.clear();
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if clear_dl {
            self.state.downloads.clear();
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if toggle_shield {
            self.toggle_shield(focused_id, &cur_url, frame);
        }
        if add_block_host {
            let h = self.new_block_host.trim().to_ascii_lowercase();
            if !h.is_empty() && !self.state.shield.custom_blocked_hosts.contains(&h) {
                self.state.shield.custom_blocked_hosts.push(h);
                self.new_block_host.clear();
                self.persist();
                self.refresh_open_internal_tabs();
            }
        }
        if let Some(i) = rm_block_host {
            if i < self.state.shield.custom_blocked_hosts.len() {
                self.state.shield.custom_blocked_hosts.remove(i);
                self.persist();
                self.refresh_open_internal_tabs();
            }
        }
        if let Some(secs) = set_idle_secs {
            self.state.idle_suspend_secs = secs;
            self.refresh_open_internal_tabs();
            self.persist();
        }
        if reset_split_ratio {
            self.state.split_ratio = 0.5;
            self.persist();
        }
        if toggle_split_now {
            self.toggle_split_view();
        }
        if let Some(id) = toggle_ext_id {
            self.toggle_extension_by_id(&id);
        }
        if do_rescan {
            self.rescan_extensions();
        }
        if do_reload {
            self.extensions_dirty = false;
            self.reload_tab_fresh(focused_id, frame);
        }
        if open_ext_tab {
            self.settings_window_open = false;
            self.open_or_focus_internal_tab("vane://extensions", frame);
        }
        if let Some(zd) = zoom_delta {
            self.adjust_zoom(focused_id, zd);
        }
        if sleep_now {
            let n = self.run_idle_suspension(true);
            feedback_msg = Some(if n > 0 {
                format!("Slept {n} background tab(s)")
            } else {
                "No eligible idle background tabs".to_string()
            });
        }
        if open_devtools {
            self.devtools_open = true;
            self.engine.request_devtools_snapshot(focused_id);
        }
        if let Some(msg) = feedback_msg {
            self.set_settings_feedback(msg);
        }
        if root_dirty {
            ctx.request_repaint();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_pane_header(
        &mut self,
        ui: &mut egui::Ui,
        p: theme::Palette,
        rect: egui::Rect,
        tab_id: u64,
        kind: PaneFocus,
        show_swap: bool,
        do_swap: &mut bool,
        close_pane: &mut Option<PaneFocus>,
    ) {
        let is_focused = self.state.split_view.focused_pane == kind;
        let (title, url) = self
            .tab_index(tab_id)
            .map(|i| (self.state.tabs[i].title.clone(), self.state.tabs[i].url.clone()))
            .unwrap_or_else(|| ("Tab".to_string(), "vane://newtab".to_string()));
        let bg_rest = if is_focused {
            p.canvas
        } else {
            lerp_color(p.frame_bg, p.surface, 0.35)
        };
        let fg = if is_focused { p.ink } else { p.ink_muted };
        let right_controls_w = if show_swap { 64.0 } else { 36.0 };

        let builder = egui::UiBuilder::new().max_rect(rect);
        ui.scope_builder(builder, |ui| {
            let click_rect = egui::Rect::from_min_size(
                rect.min,
                egui::vec2((rect.width() - right_controls_w).max(40.0), rect.height()),
            );
            let resp = ui.interact(
                click_rect,
                ui.id().with(("pane_hdr", tab_id)),
                egui::Sense::click(),
            );
            let bg = if !is_focused && resp.hovered() {
                p.surface_hover
            } else {
                bg_rest
            };
            let hdr_corners = egui::CornerRadius {
                nw: 9,
                ne: 9,
                sw: 0,
                se: 0,
            };
            ui.painter().rect_filled(rect, hdr_corners, bg);
            ui.painter().line_segment(
                [
                    egui::pos2(rect.min.x, rect.max.y - 0.5),
                    egui::pos2(rect.max.x, rect.max.y - 0.5),
                ],
                egui::Stroke::new(1.0_f32, p.hairline),
            );

            let (emblem_x, text_x) = if is_focused {
                ui.painter().circle_filled(
                    egui::pos2(rect.min.x + 13.0, rect.center().y),
                    3.0,
                    p.accent,
                );
                (rect.min.x + 28.0, rect.min.x + 41.0)
            } else {
                (rect.min.x + 16.0, rect.min.x + 29.0)
            };

            let is_priv = self.tab_index(tab_id).is_some_and(|i| self.state.tabs[i].is_private);
            paint_real_favicon(
                ui.painter(),
                egui::pos2(emblem_x, rect.center().y),
                15.0,
                &url,
                is_priv,
                &self.favicon_textures,
                &self.favicon_loader,
                &mut self.favicon_requested,
                p,
            );

            let avail_text_w = (rect.max.x - right_controls_w - text_x - 6.0).max(24.0);
            let show_host = rect.width() > 340.0 && !is_vane_url(&url);
            let host_str = if show_host { host_short(&url) } else { String::new() };
            let title_font = egui::FontId::proportional(12.5);
            let host_font = egui::FontId::proportional(11.5);
            let host_w = if show_host {
                ui.painter()
                    .layout_no_wrap(host_str.clone(), host_font.clone(), p.ink_muted)
                    .size()
                    .x
                    + 10.0
            } else {
                0.0
            };
            let title_budget = (avail_text_w - host_w).max(24.0);
            let max_c = (title_budget / 6.9).floor().max(6.0) as usize;
            let disp_title = truncate_chars(&title, max_c);
            let title_galley = ui.painter().layout_no_wrap(disp_title, title_font, fg);
            let title_end_x = text_x + title_galley.size().x;
            ui.painter().galley(
                egui::pos2(text_x, rect.center().y - title_galley.size().y * 0.5),
                title_galley,
                fg,
            );
            if show_host && title_end_x + host_w <= rect.max.x - right_controls_w {
                ui.painter().text(
                    egui::pos2(title_end_x + 8.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    host_str,
                    host_font,
                    p.ink_muted.gamma_multiply(0.75),
                );
            }

            if resp.clicked() && !is_focused {
                self.state.split_view.focused_pane = kind;
                self.sync_omnibox_to_focused();
            }

            let close_r = egui::Rect::from_center_size(
                egui::pos2(rect.max.x - 18.0, rect.center().y),
                egui::vec2(24.0, 24.0),
            );
            if show_swap {
                let swap_r = egui::Rect::from_center_size(
                    egui::pos2(close_r.min.x - 16.0, rect.center().y),
                    egui::vec2(24.0, 24.0),
                );
                let sr = ui
                    .interact(
                        swap_r,
                        ui.id().with(("pane_swap", tab_id)),
                        egui::Sense::click(),
                    )
                    .on_hover_text("Swap left and right")
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if sr.hovered() {
                    ui.painter().rect_filled(swap_r, 6.0, p.surface_hover);
                }
                draw_swap_icon(
                    ui.painter(),
                    swap_r.center(),
                    if sr.hovered() { p.accent } else { p.ink_muted },
                );
                if sr.clicked() {
                    *do_swap = true;
                }
            }

            let cr = ui
                .interact(
                    close_r,
                    ui.id().with(("pane_close", tab_id)),
                    egui::Sense::click(),
                )
                .on_hover_text("Close pane")
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if cr.hovered() {
                ui.painter().rect_filled(close_r, 6.0, p.surface_hover);
            }
            draw_close_x(
                ui.painter(),
                close_r.center(),
                3.2,
                if cr.hovered() { p.ink } else { p.ink_muted },
            );
            if cr.clicked() {
                *close_pane = Some(kind);
            }
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_cef_osr_canvas(
        &mut self,
        ui: &mut egui::Ui,
        p: theme::Palette,
        ppp: f32,
        tab_id: u64,
        tab_url: &str,
        egui_rect: egui::Rect,
        allow_kb: bool,
    ) {
        let ppp = ppp.max(1.0);
        let min_px_x = (egui_rect.min.x * ppp).round();
        let min_px_y = (egui_rect.min.y * ppp).round();
        let max_px_x = (egui_rect.max.x * ppp).round();
        let max_px_y = (egui_rect.max.y * ppp).round();
        let snapped_rect = egui::Rect::from_min_max(
            egui::pos2(min_px_x / ppp, min_px_y / ppp),
            egui::pos2(max_px_x / ppp, max_px_y / ppp),
        );
        if snapped_rect.width() < 2.0 || snapped_rect.height() < 2.0 {
            return;
        }
        if self.pip_tab_id == Some(tab_id) {
            let is_priv_tab = self
                .tab_index(tab_id)
                .is_some_and(|i| self.state.tabs[i].is_private);
            if let Some(ref mut cef) = self.cef_osr {
                cef.ensure_tab(
                    tab_id,
                    tab_url,
                    is_priv_tab,
                    self.pip_size.x.max(240.0),
                    self.pip_size.y.max(135.0),
                    ppp,
                );
            }
            self.visible_cef_tabs.push(tab_id);
            let pip_title = self
                .tab_media
                .get(&tab_id)
                .map(|m| m.title.clone())
                .filter(|s| !s.trim().is_empty())
                .or_else(|| self.tab_index(tab_id).map(|i| self.state.tabs[i].title.clone()))
                .unwrap_or_else(|| "Video".to_string());
            let card_bg = egui::Color32::from_rgb(15, 18, 28);
            ui.painter().rect_filled(snapped_rect, 0.0, card_bg);
            let cx = snapped_rect.center().x;
            let cy = snapped_rect.center().y;
            let icon_bg = egui::Rect::from_center_size(egui::pos2(cx, cy - 46.0), egui::vec2(52.0, 52.0));
            ui.painter().rect_filled(icon_bg, 16.0, egui::Color32::from_white_alpha(18));
            draw_pip_icon(ui.painter(), icon_bg.center(), true, p.accent);
            ui.painter().text(
                egui::pos2(cx, cy + 2.0),
                egui::Align2::CENTER_CENTER,
                "Playing in Picture-in-Picture",
                egui::FontId::proportional(16.0),
                egui::Color32::WHITE,
            );
            ui.painter().text(
                egui::pos2(cx, cy + 26.0),
                egui::Align2::CENTER_CENTER,
                truncate_chars(&pip_title, 54),
                egui::FontId::proportional(12.2),
                egui::Color32::from_rgb(168, 178, 196),
            );
            let btn_r = egui::Rect::from_center_size(egui::pos2(cx, cy + 64.0), egui::vec2(174.0, 34.0));
            let btn_resp = ui
                .interact(btn_r, ui.id().with(("pip_return_btn", tab_id)), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(
                btn_r,
                17.0,
                if btn_resp.hovered() {
                    lerp_color(p.accent, egui::Color32::WHITE, 0.14)
                } else {
                    p.accent
                },
            );
            ui.painter().text(
                btn_r.center(),
                egui::Align2::CENTER_CENTER,
                "Return Video to Tab",
                egui::FontId::proportional(12.4),
                p.accent_on,
            );
            if btn_resp.clicked() {
                self.media_exit_pip(tab_id);
            }
            return;
        }
        let is_priv_tab = self
            .tab_index(tab_id)
            .is_some_and(|i| self.state.tabs[i].is_private);
        if let Some(ref mut cef) = self.cef_osr {
            cef.ensure_tab(
                tab_id,
                tab_url,
                is_priv_tab,
                snapped_rect.width(),
                snapped_rect.height(),
                ppp,
            );
        }
        self.visible_cef_tabs.push(tab_id);
        let target_px_w = (snapped_rect.width() * ppp).round().max(1.0) as usize;
        let target_px_h = (snapped_rect.height() * ppp).round().max(1.0) as usize;
        let last_gen = self.cef_textures.get(&tab_id).map(|(_, g)| *g).unwrap_or(0);
        let update = self.cef_osr.as_ref().and_then(|c| {
            c.take_frame_update_into(tab_id, last_gen, &mut self.cef_upload_scratch)
        });
        if let Some(upd) = update {
            match upd {
                CefFrameUpdate::Partial {
                    x,
                    y,
                    width,
                    height,
                    generation,
                } => {
                    let expected_len = (width as usize)
                        .saturating_mul(height as usize)
                        .saturating_mul(4);
                    let can_patch = width > 0
                        && height > 0
                        && self.cef_upload_scratch.len() == expected_len
                        && self.cef_textures.get(&tab_id).is_some_and(|(tex, _)| {
                            let [tw, th] = tex.size();
                            (x as usize) + (width as usize) <= tw
                                && (y as usize) + (height as usize) <= th
                        });
                    if can_patch {
                        let [tw, th] = self.cef_textures.get(&tab_id).map(|(t, _)| t.size()).unwrap_or([0, 0]);
                        let exact_1to1 = tw.abs_diff(target_px_w) <= 2 && th.abs_diff(target_px_h) <= 2;
                        let opts = if exact_1to1 {
                            egui::TextureOptions::NEAREST
                        } else {
                            egui::TextureOptions::LINEAR
                        };
                        let sub_img = egui::ColorImage::from_rgba_unmultiplied(
                            [width as usize, height as usize],
                            &self.cef_upload_scratch,
                        );
                        if let Some((tex, g)) = self.cef_textures.get_mut(&tab_id) {
                            tex.set_partial([x as usize, y as usize], sub_img, opts);
                            *g = generation;
                        }
                    } else if let Some((fw, fh, full_rgba, fgen)) = self
                        .cef_osr
                        .as_ref()
                        .and_then(|c| c.take_frame_if_updated(tab_id, 0))
                    {
                        let fexp = (fw as usize).saturating_mul(fh as usize).saturating_mul(4);
                        if fw > 0 && fh > 0 && full_rgba.len() == fexp {
                            let exact_1to1 = (fw as usize).abs_diff(target_px_w) <= 2
                                && (fh as usize).abs_diff(target_px_h) <= 2;
                            let opts = if exact_1to1 {
                                egui::TextureOptions::NEAREST
                            } else {
                                egui::TextureOptions::LINEAR
                            };
                            let img = egui::ColorImage::from_rgba_unmultiplied(
                                [fw as usize, fh as usize],
                                &full_rgba,
                            );
                            if let Some((tex, g)) = self.cef_textures.get_mut(&tab_id) {
                                tex.set(img, opts);
                                *g = fgen;
                            }
                        }
                    }
                }
                CefFrameUpdate::Full {
                    width,
                    height,
                    generation,
                } => {
                    let expected_len = (width as usize)
                        .saturating_mul(height as usize)
                        .saturating_mul(4);
                    if width > 0 && height > 0 && self.cef_upload_scratch.len() == expected_len {
                        let exact_1to1 = (width as usize).abs_diff(target_px_w) <= 2
                            && (height as usize).abs_diff(target_px_h) <= 2;
                        let opts = if exact_1to1 {
                            egui::TextureOptions::NEAREST
                        } else {
                            egui::TextureOptions::LINEAR
                        };
                        let color_img = egui::ColorImage::from_rgba_unmultiplied(
                            [width as usize, height as usize],
                            &self.cef_upload_scratch,
                        );
                        if let Some((tex, g)) = self.cef_textures.get_mut(&tab_id) {
                            tex.set(color_img, opts);
                            *g = generation;
                        } else {
                            let tex = ui.ctx().load_texture(
                                format!("cef_osr_tab_{tab_id}"),
                                color_img,
                                opts,
                            );
                            self.cef_textures.insert(tab_id, (tex, generation));
                        }
                    }
                }
            }
        }
        if let Some((tex, _)) = self.cef_textures.get(&tab_id) {
            ui.painter().with_clip_rect(snapped_rect).image(
                tex.id(),
                snapped_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        } else {
            ui.painter().rect_filled(snapped_rect, 0.0, p.canvas);
        }
        let resp = ui.interact(
            snapped_rect,
            ui.id().with(("cef_osr_canvas", tab_id)),
            egui::Sense::click_and_drag(),
        );
        if resp.hovered() {
            if let Some(&cur) = self.cef_cursors.get(&tab_id) {
                ui.ctx()
                    .set_cursor_icon(cef_bridge::egui_cursor_from_cef(cur));
            }
        }
        let input_state = self.cef_input_states.entry(tab_id).or_default();
        if let Some(ref cef) = self.cef_osr {
            cef_bridge::forward_egui_input_to_cef(
                ui,
                cef,
                tab_id,
                snapped_rect,
                &resp,
                &mut self.cef_focused_tab,
                input_state,
                allow_kb,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn render_pane(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        p: theme::Palette,
        ppp: f32,
        tab_id: u64,
        egui_rect: egui::Rect,
        is_focused: bool,
        visible_panes: &mut Vec<(u64, ContentRect)>,
        retry_tab: &mut Option<u64>,
        home_tab: &mut Option<u64>,
    ) {
        let content_rect = ContentRect::from_logical(
            egui_rect.min.x,
            egui_rect.min.y,
            egui_rect.width(),
            egui_rect.height(),
            ppp,
        );
        if is_focused {
            self.last_pane_rect = content_rect;
        }
        let tab_url_opt = self.tab_index(tab_id).map(|i| self.state.tabs[i].url.clone());
        if let Some(tab_url) = tab_url_opt {
            if self.should_render_cef_osr(tab_id, &tab_url) {
                let allow_kb = !ui.ctx().wants_keyboard_input()
                    && !self.omnibox_focused
                    && self.context_menu.is_none();
                self.paint_cef_osr_canvas(ui, p, ppp, tab_id, &tab_url, egui_rect, allow_kb);
                return;
            }
            if self.should_render_native(tab_id, &tab_url) {
                // Pure-Rust vRenderM Native rendering — ZERO WebView2 host spawned or shown!
                let need_fetch = self
                    .native_docs
                    .get(&tab_id)
                    .is_none_or(|d| d.requested_url != tab_url && d.final_url != tab_url);
                let already_loading = self
                    .native_loading_url
                    .get(&tab_id)
                    .is_some_and(|u| u == &tab_url);
                let is_priv_tab = self
                    .tab_index(tab_id)
                    .is_some_and(|i| self.state.tabs[i].is_private);
                if need_fetch && !already_loading {
                    self.native_loading_url.insert(tab_id, tab_url.clone());
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].loading = true;
                    }
                    self.vrenderm_fetcher
                        .fetch_with_privacy(tab_id, tab_url.clone(), is_priv_tab);
                }
                let mut nav_native: Option<String> = None;
                let mut form_submit: Option<VNetRequest> = None;
                let mut reload_native = false;
                let mut switch_compat = false;
                let doc_snap = self.native_docs.get(&tab_id).cloned();
                let is_loading = self.native_loading_url.get(&tab_id).is_some_and(|u| u == &tab_url);
                let builder = egui::UiBuilder::new().max_rect(egui_rect);
                let rctx = ui.ctx().clone();
                let to_egui = |c: VColor| egui::Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a);
                let page_bg = doc_snap
                    .as_ref()
                    .and_then(|d| d.page_bg)
                    .map(to_egui)
                    .unwrap_or(p.canvas);
                let raw_fg = doc_snap.as_ref().and_then(|d| d.page_fg);
                let page_fg = match (doc_snap.as_ref().and_then(|d| d.page_bg), raw_fg) {
                    (Some(bg), Some(fg)) if bg.contrast_ratio(fg) >= 3.5 => to_egui(fg),
                    (Some(bg), _) if bg.luminance() > 0.5 => egui::Color32::from_rgb(0x18, 0x18, 0x1B),
                    (Some(_), _) => egui::Color32::from_rgb(0xF4, 0xF4, 0xF5),
                    _ => p.ink,
                };
                ui.scope_builder(builder, |ui| {
                    ui.painter().rect_filled(egui_rect, 0.0, page_bg);
                    // Slim VaneSDK vRenderM Native top bar
                    let bar_r = egui::Rect::from_min_size(
                        egui_rect.min,
                        egui::vec2(egui_rect.width(), 34.0),
                    );
                    ui.painter().rect_filled(bar_r, 0.0, p.surface);
                    ui.painter().line_segment(
                        [egui::pos2(bar_r.min.x, bar_r.max.y), egui::pos2(bar_r.max.x, bar_r.max.y)],
                        egui::Stroke::new(1.0_f32, p.hairline),
                    );
                    let bar_builder = egui::UiBuilder::new().max_rect(bar_r.shrink2(egui::vec2(12.0, 4.0)));
                    ui.scope_builder(bar_builder, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.label(
                                egui::RichText::new("VaneOS · VaneSDK v0.5 · vRenderM · vJS")
                                    .size(11.0)
                                    .strong()
                                    .color(p.accent),
                            );
                            if let Some(ref d) = doc_snap {
                                if d.error.is_none() {
                                    let hyd = d
                                        .hydration_source
                                        .as_deref()
                                        .map(|h| format!(" · {h}"))
                                        .unwrap_or_default();
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "· HTTP {} · {}ms · {} DOM · {} CSS · {} JS · {} img{hyd} · 0 WebView2",
                                            d.status_code,
                                            d.fetch_ms,
                                            d.dom_nodes,
                                            d.css_rules,
                                            d.js_scripts_run,
                                            d.images_loaded
                                        ))
                                        .size(10.6)
                                        .color(p.ink_muted),
                                    );
                                }
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if widgets::vane_chip_button(ui, &rctx, "Compatibility Host", false, p).clicked() {
                                    switch_compat = true;
                                }
                                if widgets::vane_chip_button(ui, &rctx, "Reload", false, p).clicked() {
                                    reload_native = true;
                                }
                                if widgets::vane_chip_button(ui, &rctx, "vJS Console", self.vjs_console_open, p).clicked() {
                                    self.vjs_console_open = !self.vjs_console_open;
                                }
                            });
                        });
                    });
                    let console_h = if self.vjs_console_open { 172.0_f32 } else { 0.0 };
                    let body_r = egui::Rect::from_min_max(
                        egui::pos2(egui_rect.min.x, bar_r.max.y + 1.0),
                        egui::pos2(egui_rect.max.x, (egui_rect.max.y - console_h).max(bar_r.max.y + 60.0)),
                    );
                    if self.vjs_console_open {
                        let cons_r = egui::Rect::from_min_max(
                            egui::pos2(egui_rect.min.x, body_r.max.y),
                            egui_rect.max,
                        );
                        ui.painter().rect_filled(cons_r, 0.0, p.frame_bg);
                        ui.painter().line_segment(
                            [cons_r.left_top(), cons_r.right_top()],
                            egui::Stroke::new(1.0_f32, p.border),
                        );
                        let cb = egui::UiBuilder::new().max_rect(cons_r.shrink2(egui::vec2(12.0, 8.0)));
                        let mut run_repl = false;
                        ui.scope_builder(cb, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("vJS Console (boa_engine)").size(11.2).strong().color(p.accent));
                                if let Some(ref d) = doc_snap {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "· {} script(s) · {} failed · {} mutation(s) · {} µs",
                                            d.js_scripts_run, d.js_scripts_failed, d.js_mutations, d.js_us
                                        ))
                                        .size(10.4)
                                        .color(p.ink_muted),
                                    );
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if widgets::vane_chip_button(ui, &rctx, "Clear", false, p).clicked() {
                                        self.vjs_repl_history.clear();
                                    }
                                });
                            });
                            ui.add_space(4.0);
                            egui::ScrollArea::vertical()
                                .id_salt(("vjs_console_scroll", tab_id))
                                .max_height(98.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    if let Some(ref d) = doc_snap {
                                        for entry in &d.js_console {
                                            let col = if entry.level == "error" { p.error } else { p.ink_muted };
                                            ui.label(
                                                egui::RichText::new(format!("[{}] {}", entry.level, entry.message))
                                                    .monospace()
                                                    .size(11.0)
                                                    .color(col),
                                            );
                                        }
                                    }
                                    for (cmd, out, is_err) in &self.vjs_repl_history {
                                        ui.label(egui::RichText::new(format!("> {cmd}")).monospace().size(11.0).color(p.ink));
                                        ui.label(
                                            egui::RichText::new(format!("← {out}"))
                                                .monospace()
                                                .size(11.0)
                                                .color(if *is_err { p.error } else { p.accent }),
                                        );
                                    }
                                });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new(">").monospace().strong().color(p.accent));
                                let te = ui.add(
                                    egui::TextEdit::singleline(&mut self.vjs_repl_input)
                                        .hint_text("Try: document.title  or  document.querySelectorAll('a').length  or  2 + 2")
                                        .font(egui::TextStyle::Monospace)
                                        .desired_width((cons_r.width() - 120.0).max(160.0)),
                                );
                                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    run_repl = true;
                                }
                                if widgets::apple_primary_button(ui, &rctx, "Run", p).clicked() {
                                    run_repl = true;
                                }
                            });
                        });
                        if run_repl {
                            let code = self.vjs_repl_input.trim().to_string();
                            if !code.is_empty() {
                                let raw_html = doc_snap.as_ref().map(|d| d.raw_html.as_str()).unwrap_or("");
                                let mut tree = parse_sdk_html(raw_html);
                                let mut temp_store = HashMap::new();
                                let (res, logs, muts) = eval_repl_snippet(&mut tree, &tab_url, &code, &mut temp_store);
                                for l in logs {
                                    self.vjs_repl_history.push((format!("[{}]", l.level), l.message, l.level == "error"));
                                }
                                match res {
                                    Ok(v) => {
                                        let suffix = if muts > 0 { format!("  ({muts} DOM mutation(s))") } else { String::new() };
                                        self.vjs_repl_history.push((code, format!("{v}{suffix}"), false));
                                    }
                                    Err(e) => self.vjs_repl_history.push((code, e, true)),
                                }
                                if self.vjs_repl_history.len() > 80 {
                                    let drop_n = self.vjs_repl_history.len() - 80;
                                    self.vjs_repl_history.drain(0..drop_n);
                                }
                                self.vjs_repl_input.clear();
                            }
                        }
                    }
                    let body_builder = egui::UiBuilder::new().max_rect(body_r);
                    ui.scope_builder(body_builder, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt(("vrenderm_scroll", tab_id))
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let content_max_w = 920.0_f32;
                                let pad_x = ((body_r.width() - content_max_w) * 0.5).max(28.0);
                                let avail_inner_w = (body_r.width() - pad_x * 2.0).max(240.0);
                                egui::Frame::new()
                                    .inner_margin(egui::Margin::symmetric(pad_x as i8, 22))
                                    .show(ui, |ui| {
                                        ui.set_max_width(avail_inner_w);
                                        if is_loading && doc_snap.is_none() {
                                            ui.add_space(40.0);
                                            ui.horizontal(|ui| {
                                                ui.spinner();
                                                ui.label(
                                                    egui::RichText::new(format!("Fetching via VaneSDK vNet: {tab_url}"))
                                                        .size(13.5)
                                                        .color(p.ink_muted),
                                                );
                                            });
                                        } else if let Some(ref d) = doc_snap {
                                            if let Some(ref err) = d.error {
                                                ui.add_space(28.0);
                                                ui.label(egui::RichText::new("vRenderM could not render this page").size(18.0).strong().color(page_fg));
                                                ui.add_space(6.0);
                                                ui.label(egui::RichText::new(err).color(p.error));
                                                ui.add_space(12.0);
                                                ui.horizontal(|ui| {
                                                    if widgets::apple_button(ui, &rctx, "Retry", p).clicked() {
                                                        reload_native = true;
                                                    }
                                                    if widgets::apple_primary_button(ui, &rctx, "Open in Compatibility Host", p).clicked() {
                                                        switch_compat = true;
                                                    }
                                                });
                                            } else {
                                                if d.blocks.is_empty() {
                                                    ui.label(
                                                        egui::RichText::new("No static HTML blocks extracted (this may be a JS-only app).")
                                                            .size(13.5)
                                                            .color(p.ink_muted),
                                                    );
                                                    ui.add_space(8.0);
                                                    if widgets::apple_primary_button(ui, &rctx, "Open in Compatibility Host", p).clicked() {
                                                        switch_compat = true;
                                                    }
                                                }
                                                for blk in &d.blocks {
                                                    match blk {
                                                        VRenderBlock::MediaHero(hero) => {
                                                            let (m_rel, i_rel, total_h) = compute_hero_flex_layout(
                                                                avail_inner_w,
                                                                16.0 / 9.0,
                                                                210.0,
                                                                18.0,
                                                            );
                                                            let (box_r, _) = ui.allocate_exact_size(
                                                                egui::vec2(avail_inner_w, total_h),
                                                                egui::Sense::hover(),
                                                            );
                                                            let media_r = egui::Rect::from_min_size(
                                                                egui::pos2(box_r.min.x + m_rel.x, box_r.min.y + m_rel.y),
                                                                egui::vec2(m_rel.width, m_rel.height),
                                                            );
                                                            let info_r = egui::Rect::from_min_size(
                                                                egui::pos2(box_r.min.x + i_rel.x, box_r.min.y + i_rel.y),
                                                                egui::vec2(i_rel.width, i_rel.height),
                                                            );
                                                            // Media Poster Frame (16:9, clickable to launch in Compatibility Host)
                                                            ui.painter().rect_filled(media_r, 12.0, egui::Color32::from_rgb(0x0F, 0x17, 0x2A));
                                                            if let Some(tex) = self.native_img_textures.get(&hero.image_url) {
                                                                ui.painter().image(
                                                                    tex.id(),
                                                                    media_r,
                                                                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                                    egui::Color32::WHITE,
                                                                );
                                                                ui.painter().rect_stroke(
                                                                    media_r,
                                                                    12.0,
                                                                    egui::Stroke::new(1.0_f32, p.border),
                                                                    egui::StrokeKind::Inside,
                                                                );
                                                            }
                                                            // Subtle centered Play overlay badge
                                                            let play_c = media_r.center();
                                                            ui.painter().circle_filled(
                                                                play_c,
                                                                26.0,
                                                                egui::Color32::from_rgba_unmultiplied(15, 23, 42, 188),
                                                            );
                                                            ui.painter().circle_stroke(
                                                                play_c,
                                                                26.0,
                                                                egui::Stroke::new(1.5_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 190)),
                                                            );
                                                            draw_play_icon(ui.painter(), play_c + egui::vec2(2.0, 0.0), egui::Color32::WHITE);
                                                            if !hero.duration_badge.is_empty() {
                                                                let br = egui::Rect::from_min_size(
                                                                    egui::pos2(media_r.max.x - 56.0, media_r.max.y - 26.0),
                                                                    egui::vec2(48.0, 19.0),
                                                                );
                                                                ui.painter().rect_filled(
                                                                    br,
                                                                    5.0,
                                                                    egui::Color32::from_rgba_unmultiplied(0, 0, 0, 210),
                                                                );
                                                                ui.painter().text(
                                                                    br.center(),
                                                                    egui::Align2::CENTER_CENTER,
                                                                    &hero.duration_badge,
                                                                    egui::FontId::proportional(10.5),
                                                                    egui::Color32::WHITE,
                                                                );
                                                            }
                                                            let mresp = ui.interact(
                                                                media_r,
                                                                ui.id().with(("hero_play", tab_id)),
                                                                egui::Sense::click(),
                                                            );
                                                            if mresp.hovered() {
                                                                rctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                                            }
                                                            if mresp.on_hover_text(&hero.play_in_compat_label).clicked() {
                                                                switch_compat = true;
                                                            }
                                                            // Metadata Panel
                                                            let ib = egui::UiBuilder::new().max_rect(info_r);
                                                            ui.scope_builder(ib, |ui| {
                                                                ui.vertical(|ui| {
                                                                    ui.label(
                                                                        egui::RichText::new(&hero.title)
                                                                            .size(19.0)
                                                                            .strong()
                                                                            .color(page_fg),
                                                                    );
                                                                    ui.add_space(6.0);
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        if !hero.channel.is_empty() {
                                                                            egui::Frame::new()
                                                                                .fill(p.accent_soft)
                                                                                .corner_radius(999.0)
                                                                                .inner_margin(egui::Margin::symmetric(9, 3))
                                                                                .show(ui, |ui| {
                                                                                    ui.label(
                                                                                        egui::RichText::new(&hero.channel)
                                                                                            .size(11.5)
                                                                                            .strong()
                                                                                            .color(p.accent),
                                                                                    );
                                                                                });
                                                                        }
                                                                        if !hero.meta.is_empty() {
                                                                            ui.label(
                                                                                egui::RichText::new(&hero.meta)
                                                                                    .size(12.0)
                                                                                    .color(p.ink_muted),
                                                                            );
                                                                        }
                                                                    });
                                                                    if !hero.description.is_empty() {
                                                                        ui.add_space(8.0);
                                                                        ui.label(
                                                                            egui::RichText::new(&hero.description)
                                                                                .size(12.4)
                                                                                .color(p.ink_muted),
                                                                        );
                                                                    }
                                                                    ui.add_space(12.0);
                                                                    if widgets::apple_primary_button(
                                                                        ui,
                                                                        &rctx,
                                                                        &hero.play_in_compat_label,
                                                                        p,
                                                                    )
                                                                    .clicked()
                                                                    {
                                                                        switch_compat = true;
                                                                    }
                                                                });
                                                            });
                                                            ui.add_space(18.0);
                                                        }
                                                        VRenderBlock::CardGrid { heading, cards } => {
                                                            if let Some(ref h) = heading {
                                                                ui.label(
                                                                    egui::RichText::new(h)
                                                                        .size(16.0)
                                                                        .strong()
                                                                        .color(page_fg),
                                                                );
                                                                ui.add_space(8.0);
                                                            }
                                                            let card_h = 208.0_f32;
                                                            let (rects, total_h) = compute_card_grid_layout(
                                                                avail_inner_w,
                                                                cards.len(),
                                                                212.0,
                                                                card_h,
                                                                14.0,
                                                            );
                                                            let (grid_r, _) = ui.allocate_exact_size(
                                                                egui::vec2(avail_inner_w, total_h),
                                                                egui::Sense::hover(),
                                                            );
                                                            for (ci, (card, rel)) in cards.iter().zip(rects.iter()).enumerate() {
                                                                let cr = egui::Rect::from_min_size(
                                                                    egui::pos2(grid_r.min.x + rel.x, grid_r.min.y + rel.y),
                                                                    egui::vec2(rel.width, rel.height),
                                                                );
                                                                let cresp = ui.interact(
                                                                    cr,
                                                                    ui.id().with(("vrcard", tab_id, ci)),
                                                                    egui::Sense::click(),
                                                                );
                                                                if cresp.hovered() {
                                                                    rctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                                                }
                                                                let ht = motion::snappy_hover_t(&rctx, cresp.id.with("h"), cresp.hovered());
                                                                ui.painter().rect_filled(
                                                                    cr,
                                                                    10.0,
                                                                    lerp_color(p.surface, p.surface_hover, ht * 0.65),
                                                                );
                                                                ui.painter().rect_stroke(
                                                                    cr,
                                                                    10.0,
                                                                    egui::Stroke::new(1.0_f32, lerp_color(p.border, p.accent, ht * 0.7)),
                                                                    egui::StrokeKind::Inside,
                                                                );
                                                                let thumb_h = (cr.width() * 9.0 / 16.0).round().clamp(96.0, 134.0);
                                                                let thumb_r = egui::Rect::from_min_size(
                                                                    cr.min,
                                                                    egui::vec2(cr.width(), thumb_h),
                                                                );
                                                                ui.painter().rect_filled(thumb_r, 10.0, egui::Color32::from_rgb(0x11, 0x18, 0x27));
                                                                if let Some(tex) = self.native_img_textures.get(&card.image_url) {
                                                                    ui.painter().image(
                                                                        tex.id(),
                                                                        thumb_r,
                                                                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                                                        egui::Color32::WHITE,
                                                                    );
                                                                }
                                                                if !card.badge.is_empty() {
                                                                    let br = egui::Rect::from_min_size(
                                                                        egui::pos2(thumb_r.max.x - 46.0, thumb_r.max.y - 22.0),
                                                                        egui::vec2(40.0, 17.0),
                                                                    );
                                                                    ui.painter().rect_filled(
                                                                        br,
                                                                        4.0,
                                                                        egui::Color32::from_rgba_unmultiplied(0, 0, 0, 210),
                                                                    );
                                                                    ui.painter().text(
                                                                        br.center(),
                                                                        egui::Align2::CENTER_CENTER,
                                                                        &card.badge,
                                                                        egui::FontId::proportional(9.8),
                                                                        egui::Color32::WHITE,
                                                                    );
                                                                }
                                                                let txt_x = cr.min.x + 10.0;
                                                                let max_chars = ((cr.width() - 20.0) / 6.3).max(16.0) as usize;
                                                                ui.painter().text(
                                                                    egui::pos2(txt_x, thumb_r.max.y + 18.0),
                                                                    egui::Align2::LEFT_CENTER,
                                                                    truncate_chars(&card.title, max_chars),
                                                                    egui::FontId::proportional(12.2),
                                                                    page_fg,
                                                                );
                                                                if !card.subtitle.is_empty() {
                                                                    ui.painter().text(
                                                                        egui::pos2(txt_x, thumb_r.max.y + 38.0),
                                                                        egui::Align2::LEFT_CENTER,
                                                                        truncate_chars(&card.subtitle, max_chars),
                                                                        egui::FontId::proportional(10.8),
                                                                        p.ink_muted,
                                                                    );
                                                                }
                                                                if !card.meta.is_empty() {
                                                                    ui.painter().text(
                                                                        egui::pos2(txt_x, thumb_r.max.y + 54.0),
                                                                        egui::Align2::LEFT_CENTER,
                                                                        truncate_chars(&card.meta, max_chars),
                                                                        egui::FontId::proportional(10.2),
                                                                        p.ink_muted.gamma_multiply(0.85),
                                                                    );
                                                                }
                                                                if cresp.on_hover_text(&card.title).clicked() {
                                                                    nav_native = Some(card.href.clone());
                                                                }
                                                            }
                                                            ui.add_space(16.0);
                                                        }
                                                        VRenderBlock::NavBar { links } => {
                                                            ui.horizontal_wrapped(|ui| {
                                                                ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                                                                for (lbl, href) in links {
                                                                    if widgets::vane_chip_button(ui, &rctx, lbl, false, p)
                                                                        .on_hover_text(href)
                                                                        .clicked()
                                                                    {
                                                                        nav_native = Some(href.clone());
                                                                    }
                                                                }
                                                            });
                                                            ui.add_space(10.0);
                                                        }
                                                        VRenderBlock::Heading { level, text, color } => {
                                                            let sz = match level {
                                                                1 => 27.0,
                                                                2 => 21.0,
                                                                3 => 17.0,
                                                                4 => 15.0,
                                                                _ => 13.5,
                                                            };
                                                            let fg = color.map(to_egui).unwrap_or(page_fg);
                                                            ui.add_space(if *level == 1 { 8.0 } else { 10.0 });
                                                            ui.label(egui::RichText::new(text).size(sz).strong().color(fg));
                                                            ui.add_space(4.0);
                                                        }
                                                        VRenderBlock::Paragraph { spans, color, bg } => {
                                                            let base_fg = color.map(to_egui).unwrap_or(page_fg);
                                                            let mut draw_spans = |ui: &mut egui::Ui| {
                                                                ui.horizontal_wrapped(|ui| {
                                                                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 2.0);
                                                                    for sp in spans {
                                                                        let mut rt = egui::RichText::new(&sp.text).size(14.0);
                                                                        if sp.bold { rt = rt.strong(); }
                                                                        if sp.italic { rt = rt.italics(); }
                                                                        if sp.code { rt = rt.monospace().size(12.6); }
                                                                        if let Some(ref href) = sp.href {
                                                                            rt = rt.color(p.accent);
                                                                            if ui.add(egui::Link::new(rt)).on_hover_text(href).clicked() {
                                                                                nav_native = Some(href.clone());
                                                                            }
                                                                        } else {
                                                                            rt = rt.color(sp.color.map(to_egui).unwrap_or(base_fg));
                                                                            ui.label(rt);
                                                                        }
                                                                    }
                                                                });
                                                            };
                                                            if let Some(bgc) = bg {
                                                                egui::Frame::new()
                                                                    .fill(to_egui(*bgc))
                                                                    .corner_radius(6.0)
                                                                    .inner_margin(egui::Margin::symmetric(10, 6))
                                                                    .show(ui, draw_spans);
                                                            } else {
                                                                draw_spans(ui);
                                                            }
                                                            ui.add_space(6.0);
                                                        }
                                                        VRenderBlock::Image { url, alt, link_href, .. } => {
                                                            if let Some(tex) = self.native_img_textures.get(url) {
                                                                let sz = tex.size_vec2();
                                                                let max_w = avail_inner_w.min(680.0);
                                                                let scale = if sz.x > max_w { max_w / sz.x.max(1.0) } else { 1.0 };
                                                                let draw_sz = egui::vec2(sz.x * scale, sz.y * scale);
                                                                let resp = ui.add(
                                                                    egui::Image::new((tex.id(), draw_sz))
                                                                        .corner_radius(6.0)
                                                                        .sense(if link_href.is_some() { egui::Sense::click() } else { egui::Sense::hover() }),
                                                                );
                                                                if let Some(ref href) = link_href {
                                                                    if resp.on_hover_text(href).clicked() {
                                                                        nav_native = Some(href.clone());
                                                                    }
                                                                } else if !alt.is_empty() {
                                                                    resp.on_hover_text(alt);
                                                                }
                                                            } else if !alt.is_empty() {
                                                                ui.label(egui::RichText::new(format!("[Image: {alt}]")).size(11.8).italics().color(p.ink_muted));
                                                            }
                                                            ui.add_space(6.0);
                                                        }
                                                        VRenderBlock::Form { id, action, method, fields, submit_label } => {
                                                            egui::Frame::new()
                                                                .fill(p.surface)
                                                                .corner_radius(10.0)
                                                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                                                .inner_margin(egui::Margin::same(12))
                                                                .show(ui, |ui| {
                                                                    let mut do_submit = false;
                                                                    ui.horizontal_wrapped(|ui| {
                                                                        for f in fields {
                                                                            if f.field_type == "hidden" {
                                                                                continue;
                                                                            }
                                                                            let key = (tab_id, *id, f.name.clone());
                                                                            let entry = self
                                                                                .native_form_inputs
                                                                                .entry(key)
                                                                                .or_insert_with(|| f.value.clone());
                                                                            let edit = if f.field_type == "password" {
                                                                                egui::TextEdit::singleline(entry)
                                                                                    .password(true)
                                                                                    .hint_text(&f.placeholder)
                                                                                    .desired_width(220.0)
                                                                            } else {
                                                                                egui::TextEdit::singleline(entry)
                                                                                    .hint_text(if f.placeholder.is_empty() { &f.name } else { &f.placeholder })
                                                                                    .desired_width(240.0)
                                                                            };
                                                                            let resp = ui.add(edit);
                                                                            if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                                                                do_submit = true;
                                                                            }
                                                                        }
                                                                        if widgets::apple_primary_button(ui, &rctx, submit_label, p).clicked() {
                                                                            do_submit = true;
                                                                        }
                                                                    });
                                                                    if do_submit {
                                                                        let mut ser = vane_sdk::url_form_encode_pairs(
                                                                            fields.iter().map(|f| {
                                                                                let val = if f.field_type == "hidden" {
                                                                                    f.value.clone()
                                                                                } else {
                                                                                    self.native_form_inputs
                                                                                        .get(&(tab_id, *id, f.name.clone()))
                                                                                        .cloned()
                                                                                        .unwrap_or_else(|| f.value.clone())
                                                                                };
                                                                                (f.name.clone(), val)
                                                                            }),
                                                                        );
                                                                        let req = match method {
                                                                            VHttpMethod::Post => VNetRequest::post_form(action.clone(), ser, Some(tab_url.clone())),
                                                                            VHttpMethod::Get => {
                                                                                let sep = if action.contains('?') { '&' } else { '?' };
                                                                                let target = if ser.is_empty() {
                                                                                    action.clone()
                                                                                } else {
                                                                                    format!("{action}{sep}{ser}")
                                                                                };
                                                                                ser.clear();
                                                                                let mut r = VNetRequest::get(target);
                                                                                r.referer = Some(tab_url.clone());
                                                                                r
                                                                            }
                                                                        };
                                                                        form_submit = Some(req);
                                                                    }
                                                                });
                                                            ui.add_space(8.0);
                                                        }
                                                        VRenderBlock::ListItem { ordered_idx, spans } => {
                                                            ui.horizontal_wrapped(|ui| {
                                                                let marker = match ordered_idx {
                                                                    Some(n) => format!("{n}."),
                                                                    None => "•".to_string(),
                                                                };
                                                                ui.label(egui::RichText::new(marker).color(p.accent).strong());
                                                                for sp in spans {
                                                                    let mut rt = egui::RichText::new(&sp.text).size(13.6);
                                                                    if sp.bold { rt = rt.strong(); }
                                                                    if sp.italic { rt = rt.italics(); }
                                                                    if let Some(ref href) = sp.href {
                                                                        if ui.add(egui::Link::new(rt.color(p.accent))).on_hover_text(href).clicked() {
                                                                            nav_native = Some(href.clone());
                                                                        }
                                                                    } else {
                                                                        ui.label(rt.color(sp.color.map(to_egui).unwrap_or(page_fg)));
                                                                    }
                                                                }
                                                            });
                                                            ui.add_space(2.0);
                                                        }
                                                        VRenderBlock::Table { headers, rows } => {
                                                            egui::Frame::new()
                                                                .fill(p.surface)
                                                                .corner_radius(8.0)
                                                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                                                .inner_margin(egui::Margin::same(8))
                                                                .show(ui, |ui| {
                                                                    egui::Grid::new(("vrenderm_tbl", tab_id, rows.len(), headers.len()))
                                                                        .striped(true)
                                                                        .spacing(egui::vec2(16.0, 6.0))
                                                                        .show(ui, |ui| {
                                                                            if !headers.is_empty() {
                                                                                for h in headers {
                                                                                    ui.label(egui::RichText::new(h).strong().size(12.2).color(p.ink));
                                                                                }
                                                                                ui.end_row();
                                                                            }
                                                                            for r in rows {
                                                                                for c in r {
                                                                                    ui.label(egui::RichText::new(c).size(12.0).color(p.ink));
                                                                                }
                                                                                ui.end_row();
                                                                            }
                                                                        });
                                                                });
                                                            ui.add_space(8.0);
                                                        }
                                                        VRenderBlock::Code(text) => {
                                                            egui::Frame::new()
                                                                .fill(p.surface)
                                                                .corner_radius(8.0)
                                                                .inner_margin(egui::Margin::same(10))
                                                                .show(ui, |ui| {
                                                                    ui.label(egui::RichText::new(text).monospace().size(12.2).color(p.ink));
                                                                });
                                                            ui.add_space(6.0);
                                                        }
                                                        VRenderBlock::Quote(text) => {
                                                            egui::Frame::new()
                                                                .fill(p.accent_soft)
                                                                .corner_radius(6.0)
                                                                .inner_margin(egui::Margin::symmetric(12, 8))
                                                                .show(ui, |ui| {
                                                                    ui.label(egui::RichText::new(text).italics().size(13.5).color(p.ink));
                                                                });
                                                            ui.add_space(6.0);
                                                        }
                                                        VRenderBlock::Divider => {
                                                            ui.add_space(6.0);
                                                            ui.separator();
                                                            ui.add_space(6.0);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    });
                            });
                    });
                });
                if switch_compat {
                    self.tab_force_native.remove(&tab_id);
                    self.tab_force_compat.insert(tab_id);
                    self.native_docs.remove(&tab_id);
                    self.ensure_tab_loaded(tab_id, frame, content_rect);
                } else if reload_native {
                    self.native_docs.remove(&tab_id);
                    self.native_loading_url.insert(tab_id, tab_url.clone());
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].loading = true;
                    }
                    self.vrenderm_fetcher
                        .fetch_with_privacy(tab_id, tab_url, is_priv_tab);
                } else if let Some(mut freq) = form_submit {
                    freq.private_mode = is_priv_tab;
                    let target = freq.url.clone();
                    self.native_docs.remove(&tab_id);
                    self.native_loading_url.insert(tab_id, target.clone());
                    if let Some(idx) = self.tab_index(tab_id) {
                        self.state.tabs[idx].url = target;
                        self.state.tabs[idx].loading = true;
                    }
                    self.vrenderm_fetcher.submit_form(tab_id, freq);
                } else if let Some(href) = nav_native {
                    self.navigate_tab(tab_id, &href, frame);
                }
                return;
            }
        }
        self.ensure_tab_loaded(tab_id, frame, content_rect);

        let Some(idx) = self.tab_index(tab_id) else {
            return;
        };
        if let Some(error_msg) = self.state.tabs[idx].error.clone() {
            let builder = egui::UiBuilder::new().max_rect(egui_rect);
            ui.scope_builder(builder, |ui| {
                egui::Frame::new()
                    .fill(p.canvas)
                    .inner_margin(egui::Margin::same(28))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Unable to load page")
                                .size(18.0)
                                .strong()
                                .color(p.ink),
                        );
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(error_msg).color(p.error));
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            if ui.button("Retry").clicked() {
                                *retry_tab = Some(tab_id);
                            }
                            if ui.button("Back to New Tab").clicked() {
                                *home_tab = Some(tab_id);
                            }
                        });
                    });
            });
            return;
        }

        visible_panes.push((tab_id, content_rect));
    }
}

fn sort_extensions_ublock_first(exts: &mut [LoadedExtension]) {
    exts.sort_by(|a, b| {
        let a_ub = a.id.to_ascii_lowercase().contains("ublock")
            || a.manifest.name.to_ascii_lowercase().contains("ublock");
        let b_ub = b.id.to_ascii_lowercase().contains("ublock")
            || b.manifest.name.to_ascii_lowercase().contains("ublock");
        b_ub.cmp(&a_ub).then_with(|| a.manifest.name.cmp(&b.manifest.name))
    });
}

#[allow(clippy::too_many_arguments)]
fn render_suggestion_rows(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    rect: egui::Rect,
    items: &[SuggestionItem],
    selected: Option<usize>,
    p: theme::Palette,
    deleted_history_url: &mut Option<String>,
    close_tab_id: &mut Option<u64>,
    fav_textures: &HashMap<String, egui::TextureHandle>,
    fav_loader: &FaviconLoader,
    fav_requested: &mut BTreeSet<String>,
) -> Option<SuggestionAction> {
    render_suggestion_rows_ext(
        ui,
        ctx,
        rect,
        items,
        selected,
        p,
        deleted_history_url,
        close_tab_id,
        None,
        egui::pos2(0.0, 0.0),
        fav_textures,
        fav_loader,
        fav_requested,
    )
    .map(|(a, _)| a)
}

#[allow(clippy::too_many_arguments)]
fn render_suggestion_rows_ext(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    rect: egui::Rect,
    items: &[SuggestionItem],
    selected: Option<usize>,
    p: theme::Palette,
    deleted_history_url: &mut Option<String>,
    close_tab_id: &mut Option<u64>,
    mut ctx_req: Option<&mut Option<(SuggestionAction, egui::Pos2)>>,
    popup_origin: egui::Pos2,
    fav_textures: &HashMap<String, egui::TextureHandle>,
    fav_loader: &FaviconLoader,
    fav_requested: &mut BTreeSet<String>,
) -> Option<(SuggestionAction, SuggestionOpenMode)> {
    let mut picked = None;
    let builder = egui::UiBuilder::new().max_rect(rect);
    ui.scope_builder(builder, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (idx, item) in items.iter().enumerate() {
            let (r, resp) = ui.allocate_exact_size(
                egui::vec2(rect.width(), 34.0),
                egui::Sense::click(),
            );
            let is_hist = matches!(item.kind, SuggestionKind::History);
            let is_open_tab = matches!(item.kind, SuggestionKind::OpenTab);
            let can_dismiss = is_hist || is_open_tab;
            let show_quick = ctx_req.is_some();
            let del_r = egui::Rect::from_center_size(
                egui::pos2(r.max.x - 16.0, r.center().y),
                egui::vec2(20.0, 20.0),
            );
            let newtab_r = egui::Rect::from_center_size(
                egui::pos2(
                    r.max.x - if can_dismiss { 60.0 } else { 38.0 },
                    r.center().y,
                ),
                egui::vec2(20.0, 20.0),
            );
            let split_r = egui::Rect::from_center_size(
                egui::pos2(
                    r.max.x - if can_dismiss { 38.0 } else { 16.0 },
                    r.center().y,
                ),
                egui::vec2(20.0, 20.0),
            );
            let del_resp = if can_dismiss {
                Some(ui.interact(
                    del_r,
                    ui.id().with(("sug_del", idx)),
                    egui::Sense::click(),
                ))
            } else {
                None
            };
            let nt_resp = if show_quick {
                Some(ui.interact(
                    newtab_r,
                    ui.id().with(("sug_nt", idx)),
                    egui::Sense::click(),
                ))
            } else {
                None
            };
            let sp_resp = if show_quick {
                Some(ui.interact(
                    split_r,
                    ui.id().with(("sug_sp", idx)),
                    egui::Sense::click(),
                ))
            } else {
                None
            };
            let is_sel = selected == Some(idx);
            let row_hov = resp.hovered()
                || del_resp.as_ref().is_some_and(|d| d.hovered())
                || nt_resp.as_ref().is_some_and(|d| d.hovered())
                || sp_resp.as_ref().is_some_and(|d| d.hovered());
            if row_hov {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if is_sel {
                ui.painter().rect_filled(r, 6.0, p.accent_soft);
            } else if row_hov {
                ui.painter().rect_filled(r, 6.0, p.surface_hover);
            }
            let ic = egui::pos2(r.min.x + 17.0, r.center().y);
            let ic_col = if is_sel { p.accent } else { p.ink_muted };
            let url_opt = item.url.as_deref().filter(|u| !u.trim().is_empty() && !is_vane_url(u));
            if let Some(u) = url_opt {
                paint_real_favicon(
                    ui.painter(),
                    ic,
                    15.5,
                    u,
                    false,
                    fav_textures,
                    fav_loader,
                    fav_requested,
                    p,
                );
            } else {
                match item.kind {
                    SuggestionKind::OpenTab => draw_open_tab_icon(ui.painter(), ic, ic_col),
                    SuggestionKind::Bookmark => {
                        draw_star_icon(ui.painter(), ic, 5.2, true, p.warning);
                    }
                    SuggestionKind::History => draw_clock_icon(ui.painter(), ic, 5.1, ic_col),
                    SuggestionKind::SearchQuery | SuggestionKind::LiveSuggest => {
                        draw_search_icon(ui.painter(), ic, 4.9, ic_col);
                    }
                }
            }
            let right_pad = if row_hov || is_sel {
                if show_quick && can_dismiss {
                    76.0
                } else if show_quick {
                    54.0
                } else if can_dismiss {
                    30.0
                } else {
                    10.0
                }
            } else {
                10.0
            };
            let sub_w = ui
                .painter()
                .layout_no_wrap(
                    item.sublabel.clone(),
                    egui::FontId::proportional(11.0),
                    p.ink_muted,
                )
                .size()
                .x
                .min(130.0);
            let label_max_w = (r.width() - 38.0 - sub_w - right_pad - 12.0).max(60.0);
            let max_c = (label_max_w / 6.9).floor().max(8.0) as usize;
            ui.painter().text(
                egui::pos2(r.min.x + 34.0, r.center().y),
                egui::Align2::LEFT_CENTER,
                truncate_chars(&item.label, max_c),
                egui::FontId::proportional(12.5),
                p.ink,
            );
            if is_open_tab {
                let pill_w = 88.0_f32;
                let pill_r = egui::Rect::from_center_size(
                    egui::pos2(r.max.x - right_pad - pill_w * 0.5, r.center().y),
                    egui::vec2(pill_w, 20.0),
                );
                ui.painter().rect_filled(pill_r, 999.0, p.accent_soft);
                ui.painter().rect_stroke(
                    pill_r,
                    999.0,
                    egui::Stroke::new(0.9_f32, p.accent.gamma_multiply(0.45)),
                    egui::StrokeKind::Inside,
                );
                ui.painter().text(
                    pill_r.center(),
                    egui::Align2::CENTER_CENTER,
                    "Switch to tab",
                    egui::FontId::proportional(10.2),
                    p.accent,
                );
            } else {
                ui.painter().text(
                    egui::pos2(r.max.x - right_pad, r.center().y),
                    egui::Align2::RIGHT_CENTER,
                    truncate_chars(&item.sublabel, 20),
                    egui::FontId::proportional(11.0),
                    p.ink_muted,
                );
            }
            if let Some(nr) = nt_resp {
                if row_hov || is_sel {
                    if nr.hovered() {
                        ui.painter().rect_filled(newtab_r, 5.0, p.accent_soft);
                    }
                    draw_plus_icon(
                        ui.painter(),
                        newtab_r.center(),
                        3.5,
                        if nr.hovered() { p.accent } else { p.ink_muted },
                    );
                }
                if nr.clicked() {
                    picked = Some((item.action.clone(), SuggestionOpenMode::NewTab));
                    continue;
                }
            }
            if let Some(sr) = sp_resp {
                if row_hov || is_sel {
                    if sr.hovered() {
                        ui.painter().rect_filled(split_r, 5.0, p.accent_soft);
                    }
                    let sp_col = if sr.hovered() { p.accent } else { p.ink_muted };
                    let sp_box = egui::Rect::from_center_size(split_r.center(), egui::vec2(11.0, 9.0));
                    ui.painter().rect_stroke(sp_box, 2.0, egui::Stroke::new(1.1_f32, sp_col), egui::StrokeKind::Inside);
                    ui.painter().line_segment(
                        [egui::pos2(sp_box.center().x, sp_box.min.y + 1.0), egui::pos2(sp_box.center().x, sp_box.max.y - 1.0)],
                        egui::Stroke::new(1.0_f32, sp_col),
                    );
                }
                if sr.clicked() {
                    picked = Some((item.action.clone(), SuggestionOpenMode::SplitView));
                    continue;
                }
            }
            if let Some(dresp) = del_resp {
                if row_hov || is_sel {
                    if dresp.hovered() {
                        ui.painter().rect_filled(del_r, 5.0, p.surface_active);
                    }
                    draw_close_x(
                        ui.painter(),
                        del_r.center(),
                        3.0,
                        if dresp.hovered() { p.error } else { p.ink_muted },
                    );
                }
                let tip = if is_open_tab {
                    "Close open tab (Shift+Del)"
                } else {
                    "Remove from history (Shift+Del)"
                };
                if dresp.on_hover_text(tip).clicked() {
                    match &item.action {
                        SuggestionAction::SwitchTab(tid) if is_open_tab => {
                            *close_tab_id = Some(*tid);
                        }
                        SuggestionAction::Navigate(u) if is_hist => {
                            *deleted_history_url = Some(u.clone());
                        }
                        _ => {}
                    }
                    continue;
                }
            }
            if resp.secondary_clicked() {
                if let Some(slot) = ctx_req.as_deref_mut() {
                    let pt = resp.interact_pointer_pos().unwrap_or(r.center());
                    *slot = Some((item.action.clone(), popup_origin + pt.to_vec2()));
                }
                continue;
            }
            if resp.clicked() {
                picked = Some((item.action.clone(), SuggestionOpenMode::CurrentTab));
            }
        }
    });
    picked
}

impl VaneApp {
    /// Apple Liquid Glass right-click webpage context menu popup.
    fn render_context_menu_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        let Some((tab_id, info, pos)) = self.context_menu.clone() else {
            return;
        };
        let is_priv = self.tab_index(tab_id).is_some_and(|i| self.state.tabs[i].is_private);
        let has_link = !info.link_url.trim().is_empty();
        let has_img = !info.img_url.trim().is_empty();
        let has_sel = !info.selected_text.trim().is_empty();
        let sel_short = truncate_chars(info.selected_text.trim(), 18);

        let mut actions: Vec<Option<(&'static str, String, &'static str)>> = Vec::new();
        if has_link {
            actions.push(Some(("open_link", "Open Link in New Tab".to_string(), "")));
            actions.push(Some(("split_link", "Open Link in Split View".to_string(), "")));
            actions.push(Some(("priv_link", "Open Link in Vane Veil".to_string(), "")));
            actions.push(Some(("copy_link", "Copy Link Address".to_string(), "")));
            actions.push(None);
        }
        if has_img {
            actions.push(Some(("open_img", "Open image in new tab".to_string(), "")));
            actions.push(Some(("save_img", "Save image as...".to_string(), "")));
            actions.push(Some(("copy_img_px", "Copy image".to_string(), "")));
            actions.push(Some(("copy_img", "Copy image address".to_string(), "")));
            if self.state.enable_vane_ai {
                actions.push(Some(("lens_img", "Search image with Vane Lens".to_string(), "")));
                actions.push(Some(("gemini_img", "Ask Gemini about image".to_string(), "")));
            }
            actions.push(Some(("qr_img", "Create QR code for image".to_string(), "")));
            actions.push(None);
        }
        if info.is_editable {
            actions.push(Some(("cut", "Cut".to_string(), "Ctrl+X")));
            actions.push(Some(("copy_sel", "Copy".to_string(), "Ctrl+C")));
            actions.push(Some(("paste", "Paste".to_string(), "Ctrl+V")));
            actions.push(None);
        } else if has_sel {
            actions.push(Some(("copy_sel", "Copy".to_string(), "Ctrl+C")));
            actions.push(Some((
                "search_sel",
                format!("Search {} for \"{sel_short}\"", self.state.search_engine.label()),
                "",
            )));
            actions.push(None);
        }
        actions.push(Some(("back", "Back".to_string(), "Alt+Left")));
        actions.push(Some(("forward", "Forward".to_string(), "Alt+Right")));
        actions.push(Some(("reload", "Reload".to_string(), "Ctrl+R")));
        actions.push(None);
        if self.state.enable_vane_ai {
            actions.push(Some(("ask_gemini_tab", "Ask Gemini".to_string(), "")));
            actions.push(Some(("circle_search", "Circle to Search this tab".to_string(), "")));
        }
        actions.push(Some(("clip_note", "Clip to Vane Notes".to_string(), "")));
        if !is_vane_url(&info.page_url) && !info.page_url.is_empty() {
            actions.push(Some(("translate_page", "Translate to English".to_string(), "")));
            actions.push(Some(("qr_page", "Create QR code for page".to_string(), "")));
            actions.push(Some(("copy_page", "Copy page URL".to_string(), "")));
            actions.push(Some(("print", "Print...".to_string(), "Ctrl+P")));
            actions.push(Some(("view_source", "View page source".to_string(), "Ctrl+U")));
        }
        actions.push(Some(("inspect", "Inspect (vEngine DevTools)".to_string(), "F12")));

        let mut height = 16.0_f32;
        for a in &actions {
            height += if a.is_some() { 30.0 } else { 11.0 };
        }
        let pop_w = 276.0_f32;
        let pop_h = height.round();
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or_else(|| egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0)));
        let max_x = (root_rect.max.x - pop_w - 4.0).max(root_rect.min.x + 4.0);
        let max_y = (root_rect.max.y - pop_h - 4.0).max(root_rect.min.y + 4.0);
        let pop_x = pos.x.clamp(root_rect.min.x + 4.0, max_x).round();
        let pop_y = pos.y.clamp(root_rect.min.y + 4.0, max_y).round();

        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .context_menu_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(120));
        let mut chosen: Option<&'static str> = None;
        let mut close_menu = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_context_menu");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Context")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Context", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.context_menu_was_focused = true;
            }
            if esc || (self.context_menu_was_focused && !focused && !in_grace) {
                close_menu = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(0))
                .show(pop_ctx, |ui| {
                    let inner = pop_ctx.screen_rect().shrink2(egui::vec2(8.0, 8.0));
                    let b = egui::UiBuilder::new().max_rect(inner);
                    ui.scope_builder(b, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        for entry in &actions {
                            match entry {
                                None => {
                                    let (lr, _) = ui.allocate_exact_size(
                                        egui::vec2(inner.width(), 11.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(lr.min.x + 8.0, lr.center().y),
                                            egui::pos2(lr.max.x - 8.0, lr.center().y),
                                        ],
                                        egui::Stroke::new(1.0_f32, p.hairline),
                                    );
                                }
                                Some((key, label, shortcut)) => {
                                    let (r, resp) = ui.allocate_exact_size(
                                        egui::vec2(inner.width(), 30.0),
                                        egui::Sense::click(),
                                    );
                                    let row_ht = motion::snappy_hover_t(
                                        pop_ctx,
                                        resp.id.with(("ctx_h", *key)),
                                        resp.hovered(),
                                    );
                                    if resp.hovered() {
                                        pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if row_ht > 0.01 {
                                        ui.painter().rect_filled(
                                            r,
                                            7.0,
                                            lerp_color(
                                                egui::Color32::TRANSPARENT,
                                                p.accent_soft,
                                                row_ht,
                                            ),
                                        );
                                    }
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 12.0, r.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(label, 24),
                                        egui::FontId::proportional(12.5),
                                        lerp_color(p.ink, p.accent, row_ht),
                                    );
                                    if !shortcut.is_empty() {
                                        ui.painter().text(
                                            egui::pos2(r.max.x - 10.0, r.center().y),
                                            egui::Align2::RIGHT_CENTER,
                                            *shortcut,
                                            egui::FontId::proportional(10.5),
                                            p.ink_muted,
                                        );
                                    }
                                    if resp.clicked() {
                                        chosen = Some(*key);
                                    }
                                }
                            }
                        }
                    });
                });
        });

        if let Some(key) = chosen {
            self.context_menu = None;
            match key {
                "open_link" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: info.link_url,
                        is_private: is_priv,
                    });
                }
                "split_link" => {
                    self.pending_ctx_action = Some(PendingContextAction::SplitUrl {
                        tab_id,
                        url: info.link_url,
                        is_private: is_priv,
                    });
                }
                "priv_link" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: info.link_url,
                        is_private: true,
                    });
                }
                "copy_link" => ctx.copy_text(info.link_url),
                "open_img" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: info.img_url,
                        is_private: is_priv,
                    });
                }
                "lens_img" => {
                    let enc = vane_engine::suggest::percent_encode_query(&info.img_url);
                    let lens_url = format!("https://lens.google.com/uploadbyurl?url={enc}");
                    self.pending_ctx_action = Some(PendingContextAction::OpenInAiPanel(lens_url));
                }
                "gemini_img" => {
                    ctx.copy_text(info.img_url);
                    self.pending_ctx_action = Some(PendingContextAction::OpenInAiPanel(GEMINI_URL.to_string()));
                    self.set_notice("Image URL copied — paste in Gemini.", false);
                }
                "save_img" => {
                    let js_u = serde_json::to_string(&info.img_url).unwrap_or_else(|_| "\"\"".to_string());
                    self.engine.eval_js(
                        tab_id,
                        &format!("(function(){{ const a = document.createElement('a'); a.href = {js_u}; a.download = ''; document.body.appendChild(a); a.click(); a.remove(); }})();"),
                    );
                }
                "copy_img_px" => {
                    self.engine.copy_image_via_page(tab_id, &info.img_url);
                }
                "copy_img" => ctx.copy_text(info.img_url),
                "qr_img" => self.qr_popup_url = Some(info.img_url),
                "qr_page" => self.qr_popup_url = Some(info.page_url),
                "translate_page" => {
                    let enc = vane_engine::suggest::percent_encode_query(&info.page_url);
                    let t_url = format!("https://translate.google.com/translate?sl=auto&tl=en&u={enc}");
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl { url: t_url, is_private: is_priv });
                }
                "ask_gemini_tab" => {
                    self.pending_gemini_prompt = Some(String::new());
                    self.engine.request_page_context(tab_id);
                    self.pending_ctx_action = Some(PendingContextAction::OpenInAiPanel(GEMINI_URL.to_string()));
                }
                "circle_search" => {
                    self.start_circle_to_search(frame, ctx);
                }
                "clip_note" => {
                    let ts = now_secs();
                    let title = if !info.selected_text.trim().is_empty() {
                        truncate_chars(info.selected_text.trim(), 48)
                    } else {
                        vane_core::short_title_for_url(&info.page_url)
                    };
                    let body_txt = if !info.selected_text.trim().is_empty() {
                        format!("<p>{}</p>", info.selected_text.replace('<', "&lt;").replace('>', "&gt;"))
                    } else {
                        format!("<p>Bookmarked from <a href=\"{}\">{}</a></p>", info.page_url, info.page_url)
                    };
                    self.notes_store.notes.insert(0, NoteItem {
                        id: format!("clip-{ts}"),
                        folder_id: "clips".to_string(),
                        title,
                        body_html: body_txt,
                        pinned: false,
                        created_secs: ts,
                        updated_secs: ts,
                        source_url: info.page_url.clone(),
                        deleted: false,
                    });
                    let _ = save_notes_atomic(&self.notes_path, &self.notes_store);
                    self.set_notice("Clipped to Vane Notes.", false);
                }
                "copy_sel" => ctx.copy_text(info.selected_text),
                "cut" => self.engine.eval_js(tab_id, "document.execCommand('cut');"),
                "paste" => self.engine.eval_js(tab_id, "document.execCommand('paste');"),
                "search_sel" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: info.selected_text,
                        is_private: is_priv,
                    });
                }
                "back" => self.go_back(tab_id, frame),
                "forward" => self.go_forward(tab_id, frame),
                "reload" => {
                    let data = self.build_internal_data_for(is_priv);
                    self.engine.reload(tab_id, &info.page_url, &data);
                }
                "new_tab" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: "vane://newtab".to_string(),
                        is_private: false,
                    });
                }
                "new_priv" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: "vane://newtab".to_string(),
                        is_private: true,
                    });
                }
                "copy_page" => ctx.copy_text(info.page_url),
                "print" => self.engine.eval_js(tab_id, "window.print();"),
                "view_source" => {
                    let src = if info.page_url.to_ascii_lowercase().starts_with("view-source:") {
                        info.page_url
                    } else {
                        format!("view-source:{}", info.page_url)
                    };
                    self.pending_ctx_action = Some(PendingContextAction::OpenUrl {
                        url: src,
                        is_private: is_priv,
                    });
                }
                "inspect" => {
                    self.pending_ctx_action = Some(PendingContextAction::OpenDevTools(tab_id));
                }
                _ => {}
            }
        } else if close_menu {
            self.context_menu = None;
        }
    }

    /// Custom hover action panel opened when clicking an already-active tab.
    fn render_tab_action_menu_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        _sidebar_visible: bool,
        _sidebar_w: f32,
    ) {
        let Some((tab_id, pos)) = self.tab_action_menu else {
            return;
        };
        let Some(idx) = self.tab_index(tab_id) else {
            self.tab_action_menu = None;
            return;
        };
        let title = self.state.tabs[idx].title.clone();
        let url = self.state.tabs[idx].url.clone();
        let is_priv = self.state.tabs[idx].is_private;
        let is_paired = self.state.tabs[idx].split_partner.is_some();
        let is_bookmarked = self.state.bookmarks.iter().any(|b| b.url == url);
        let site_badge = site_search_label(&url);
        let has_media = self.tab_media.get(&tab_id).is_some_and(|m| m.active);
        let has_video = self.tab_media.get(&tab_id).is_some_and(|m| m.has_video);
        let media_in_pip = self.tab_media.get(&tab_id).is_some_and(|m| m.in_pip);
        let media_playing = self.tab_media.get(&tab_id).is_some_and(|m| m.playing);
        let media_muted = self.tab_media.get(&tab_id).is_some_and(|m| m.muted);
        let current_group_id = self.state.tabs[idx].group_id;
        let groups_for_menu: Vec<(u64, String)> = self
            .state
            .tab_groups
            .iter()
            .map(|g| (g.id, g.name.clone()))
            .collect();

        let mut items: Vec<Option<(String, String)>> = Vec::new();
        let search_label = if let Some(lbl) = site_badge {
            format!("Search on {lbl} (Ctrl+Space)")
        } else {
            "Universal Search (Ctrl+Space)".to_string()
        };
        items.push(Some(("quick_search".to_string(), search_label)));
        items.push(None);
        items.push(Some(("reload".to_string(), "Reload Tab (Ctrl+R)".to_string())));
        items.push(Some(("dup".to_string(), "Duplicate Tab".to_string())));
        if !is_vane_url(&url) {
            items.push(Some(("copy_url".to_string(), "Copy Page Link".to_string())));
            let is_native_tab = self.should_render_native(tab_id, &url);
            items.push(Some((
                "toggle_vrenderm".to_string(),
                if is_native_tab {
                    "Switch to Compatibility Host".to_string()
                } else {
                    "Render in vRenderM Native".to_string()
                },
            )));
            items.push(Some((
                "pin".to_string(),
                if is_bookmarked {
                    "Unpin from Favorites".to_string()
                } else {
                    "Pin to Favorites".to_string()
                },
            )));
        }
        items.push(None);
        items.push(Some(("grp_new".to_string(), "Add to New Group".to_string())));
        for (gid, gname) in &groups_for_menu {
            if current_group_id != Some(*gid) {
                items.push(Some((
                    format!("grp_add:{gid}"),
                    format!("Move to {}", truncate_chars(gname, 16)),
                )));
            }
        }
        if current_group_id.is_some() {
            items.push(Some(("grp_remove".to_string(), "Remove from Group".to_string())));
        }
        if has_media {
            items.push(None);
            items.push(Some((
                "media_play".to_string(),
                if media_playing {
                    "Pause Media".to_string()
                } else {
                    "Play Media".to_string()
                },
            )));
            if has_video {
                items.push(Some((
                    "media_pip".to_string(),
                    if media_in_pip {
                        "Exit Picture-in-Picture".to_string()
                    } else {
                        "Picture-in-Picture (Alt+P)".to_string()
                    },
                )));
            }
            items.push(Some((
                "media_mute".to_string(),
                if media_muted {
                    "Unmute Tab".to_string()
                } else {
                    "Mute Tab".to_string()
                },
            )));
        }
        items.push(None);
        let focused_id = self.focused_tab_id();
        if is_paired {
            items.push(Some(("split_unlink".to_string(), "Separate Split View".to_string())));
        } else if tab_id != focused_id {
            items.push(Some(("split_with".to_string(), "Split with Active Tab".to_string())));
        } else {
            items.push(Some(("split_toggle".to_string(), "Open in Split View (Ctrl+\\)".to_string())));
        }
        items.push(Some(("new_tab".to_string(), "New Tab (Ctrl+T)".to_string())));
        items.push(Some(("new_priv".to_string(), "New Veil Tab".to_string())));
        items.push(None);
        items.push(Some(("close".to_string(), "Close Tab (Ctrl+W)".to_string())));
        if self.state.tabs.len() > 1 {
            items.push(Some(("close_others".to_string(), "Close Other Tabs".to_string())));
        }

        let header_h = 46.0_f32;
        let mut h = 16.0 + header_h;
        for it in &items {
            h += if it.is_some() { 30.0 } else { 11.0 };
        }
        let pop_w = 264.0_f32;
        let pop_h = h.round();
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or_else(|| egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 800.0)));
        let max_x = (root_rect.max.x - pop_w - 4.0).max(root_rect.min.x + 4.0);
        let max_y = (root_rect.max.y - pop_h - 4.0).max(root_rect.min.y + 4.0);
        let pop_x = pos.x.clamp(root_rect.min.x + 4.0, max_x).round();
        let pop_y = pos.y.clamp(root_rect.min.y + 4.0, max_y).round();

        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .tab_action_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));
        let mut chosen: Option<String> = None;
        let mut close_pop = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_tab_action_menu");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Tab Actions")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Tab Actions", dark, border_rgb);
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused {
                self.tab_action_was_focused = true;
            }
            if esc || (self.tab_action_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(0))
                .show(pop_ctx, |ui| {
                    let inner = pop_ctx.screen_rect().shrink2(egui::vec2(8.0, 8.0));
                    let b = egui::UiBuilder::new().max_rect(inner);
                    ui.scope_builder(b, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        let (hdr_r, _) = ui.allocate_exact_size(
                            egui::vec2(inner.width(), header_h),
                            egui::Sense::hover(),
                        );
                        paint_real_favicon(
                            ui.painter(),
                            egui::pos2(hdr_r.min.x + 14.0, hdr_r.center().y),
                            17.0,
                            &url,
                            is_priv,
                            &self.favicon_textures,
                            &self.favicon_loader,
                            &mut self.favicon_requested,
                            p,
                        );
                        ui.painter().text(
                            egui::pos2(hdr_r.min.x + 30.0, hdr_r.center().y - 7.0),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&title, 24),
                            egui::FontId::proportional(12.5),
                            p.ink,
                        );
                        ui.painter().text(
                            egui::pos2(hdr_r.min.x + 30.0, hdr_r.center().y + 8.0),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&host_short(&url), 28),
                            egui::FontId::proportional(11.0),
                            p.ink_muted,
                        );
                        ui.painter().line_segment(
                            [
                                egui::pos2(hdr_r.min.x + 4.0, hdr_r.max.y - 1.0),
                                egui::pos2(hdr_r.max.x - 4.0, hdr_r.max.y - 1.0),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );

                        for entry in &items {
                            match entry {
                                None => {
                                    let (lr, _) = ui.allocate_exact_size(
                                        egui::vec2(inner.width(), 9.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().line_segment(
                                        [
                                            egui::pos2(lr.min.x + 6.0, lr.center().y),
                                            egui::pos2(lr.max.x - 6.0, lr.center().y),
                                        ],
                                        egui::Stroke::new(1.0_f32, p.hairline),
                                    );
                                }
                                Some((key, label)) => {
                                    let (r, resp) = ui.allocate_exact_size(
                                        egui::vec2(inner.width(), 28.0),
                                        egui::Sense::click(),
                                    );
                                    let is_close = key == "close" || key == "close_others";
                                    let row_ht = motion::snappy_hover_t(
                                        pop_ctx,
                                        resp.id.with(("tam_h", key.as_str())),
                                        resp.hovered(),
                                    );
                                    if resp.hovered() {
                                        pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                    }
                                    if row_ht > 0.01 {
                                        let target_bg = if is_close {
                                            p.close_hover.gamma_multiply(0.14)
                                        } else {
                                            p.accent_soft
                                        };
                                        ui.painter().rect_filled(
                                            r,
                                            7.0,
                                            lerp_color(egui::Color32::TRANSPARENT, target_bg, row_ht),
                                        );
                                    }
                                    let text_col = lerp_color(
                                        p.ink,
                                        if is_close { p.close_hover } else { p.accent },
                                        row_ht,
                                    );
                                    ui.painter().text(
                                        egui::pos2(r.min.x + 10.0, r.center().y),
                                        egui::Align2::LEFT_CENTER,
                                        truncate_chars(label, 30),
                                        egui::FontId::proportional(12.5),
                                        text_col,
                                    );
                                    if resp.clicked() {
                                        chosen = Some(key.clone());
                                    }
                                }
                            }
                        }
                    });
                });
        });

        if let Some(key) = chosen {
            self.tab_action_menu = None;
            self.tab_action_opened_at = None;
            self.tab_action_was_focused = false;
            match key.as_str() {
                "quick_search" => self.open_quick_search(),
                "reload" => {
                    let data = self.build_internal_data_for(is_priv);
                    self.engine.reload(tab_id, &url, &data);
                }
                "dup" => self.duplicate_tab(tab_id, frame),
                "copy_url" => ctx.copy_text(url),
                "toggle_vrenderm" => {
                    if self.should_render_native(tab_id, &url) {
                        self.tab_force_native.remove(&tab_id);
                        self.tab_force_compat.insert(tab_id);
                        self.native_docs.remove(&tab_id);
                        self.ensure_tab_loaded(tab_id, frame, self.last_pane_rect);
                        self.set_notice("Switched tab to Compatibility Host.", false);
                    } else {
                        self.tab_force_compat.remove(&tab_id);
                        self.tab_force_native.insert(tab_id);
                        self.native_docs.remove(&tab_id);
                        self.native_loading_url.insert(tab_id, url.clone());
                        self.engine.unload_tab(tab_id);
                        self.vrenderm_fetcher.fetch(tab_id, url);
                        self.set_notice("Switched tab to pure-Rust vRenderM Native (0 WebView2).", false);
                    }
                }
                "pin" => {
                    if is_bookmarked {
                        self.state.bookmarks.retain(|b| b.url != url);
                        self.refresh_open_internal_tabs();
                        self.persist();
                    } else {
                        self.pin_url(title, url);
                    }
                }
                "grp_new" => {
                    let gname = format!("Group {}", self.state.tab_groups.len() + 1);
                    let gcol = TabGroupColor::ALL
                        [self.state.tab_groups.len() % TabGroupColor::ALL.len()];
                    let gid = self.create_tab_group(gname, gcol);
                    if let Some(i) = self.tab_index(tab_id) {
                        self.state.tabs[i].group_id = Some(gid);
                        self.persist();
                    }
                }
                "grp_remove" => {
                    if let Some(i) = self.tab_index(tab_id) {
                        self.state.tabs[i].group_id = None;
                        self.persist();
                    }
                }
                "media_play" => self.media_toggle_play(tab_id),
                "media_pip" => self.media_toggle_pip(tab_id),
                "media_mute" => self.media_toggle_mute(tab_id),
                "split_unlink" => self.unlink_split_pair(tab_id),
                "split_with" => self.activate_split_with(self.focused_tab_id(), tab_id),
                "split_toggle" => self.toggle_split_view(),
                "new_tab" => {
                    let id = self.open_new_tab("vane://newtab", true);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                }
                "new_priv" => {
                    let id = self.open_new_tab_with_privacy("vane://newtab", true, true);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                }
                "close" => self.close_tab(tab_id),
                "close_others" => self.close_other_tabs(tab_id),
                other => {
                    if let Some(gid_str) = other.strip_prefix("grp_add:") {
                        if let Ok(gid) = gid_str.parse::<u64>() {
                            if let Some(i) = self.tab_index(tab_id) {
                                self.state.tabs[i].group_id = Some(gid);
                                self.persist();
                            }
                        }
                    }
                }
            }
        } else if close_pop {
            self.tab_action_menu = None;
            self.tab_action_opened_at = None;
            self.tab_action_was_focused = false;
        }
    }

    /// Ctrl+Space Universal / Contextual Site Search Launcher (native Win11 rounded card).
    fn render_quick_search_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
        current_url: &str,
    ) {
        if !self.quick_search_open {
            return;
        }
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or_else(|| egui::Rect::from_min_size(egui::pos2(120.0, 80.0), egui::vec2(1200.0, 760.0)));
        let focused_is_priv = self
            .tab_index(focused_id)
            .is_some_and(|i| self.state.tabs[i].is_private);

        let site_lbl = site_search_label(current_url);
        let site_active = self.quick_search_site_scoped && site_lbl.is_some();
        let active_badge = if site_active {
            site_lbl.clone().unwrap_or_else(|| "Google".to_string())
        } else {
            self.state.search_engine.label().to_string()
        };

        let q_trim = self.quick_search_query.trim();
        let suggestions: Vec<SuggestionItem> = if q_trim.is_empty() && !focused_is_priv {
            self.collect_suggestions("", focused_id)
                .into_iter()
                .take(4)
                .collect()
        } else if !q_trim.is_empty() {
            let mut list = Vec::new();
            let resolved_main = resolve_quick_search_url(
                current_url,
                q_trim,
                site_active,
                self.state.search_engine,
            );
            list.push(SuggestionItem {
                label: if site_active {
                    format!("Search {} for \"{}\"", active_badge, q_trim)
                } else {
                    format!(
                        "Search {} for \"{}\"",
                        self.state.search_engine.label(),
                        q_trim
                    )
                },
                sublabel: if site_active {
                    "Active tab · Tab switches mode".to_string()
                } else {
                    "Enter · Universal".to_string()
                },
                kind: SuggestionKind::SearchQuery,
                action: SuggestionAction::Navigate(resolved_main),
                url: if site_active && !is_vane_url(current_url) {
                    Some(current_url.to_string())
                } else {
                    None
                },
            });
            if site_active {
                let uni_url = resolve_quick_search_url(
                    "vane://newtab",
                    q_trim,
                    false,
                    self.state.search_engine,
                );
                list.push(SuggestionItem {
                    label: format!(
                        "Search {} universally for \"{}\"",
                        self.state.search_engine.label(),
                        q_trim
                    ),
                    sublabel: self.state.search_engine.label().to_string(),
                    kind: SuggestionKind::SearchQuery,
                    action: SuggestionAction::Navigate(uni_url),
                    url: None,
                });
            }
            for extra in self.collect_suggestions(q_trim, focused_id) {
                if !matches!(extra.kind, SuggestionKind::SearchQuery) && list.len() < 6 {
                    list.push(extra);
                }
            }
            list
        } else {
            Vec::new()
        };

        let row_h = 34.0_f32;
        let top_h = 46.0_f32;
        let cmd_answer = evaluate_command(q_trim, &self.fx_rates_usd);
        let cmd_h = if cmd_answer.is_some() { 64.0_f32 } else { 0.0 };
        let suggest_h = if suggestions.is_empty() {
            0.0
        } else {
            8.0 + (suggestions.len() as f32) * row_h + 6.0
        };
        let card_w = (root_rect.width() - 80.0).min(568.0).max(360.0).round();
        let card_h = (top_h + cmd_h + suggest_h).round();
        let pop_w = card_w;
        let pop_h = card_h;
        let pop_x = (root_rect.center().x - pop_w * 0.5).round();
        let pop_y = (root_rect.min.y + root_rect.height() * 0.16)
            .max(root_rect.min.y + 40.0)
            .round();

        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let in_grace = self
            .quick_search_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(160));

        let mut close_qs = false;
        let mut submit_qs = false;
        let mut open_in_new_tab = false;
        let mut chosen_action: Option<SuggestionAction> = None;
        let mut toggle_scope = false;
        let mut deleted_history_url: Option<String> = None;
        let mut close_tab_id: Option<u64> = None;
        let mut copy_cmd_answer: Option<(String, String)> = None;
        let mut open_customize = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_quick_search_launcher");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Quick Search")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Quick Search", dark, border_rgb);
            let (esc, enter, tab_key, down, up, mod_new_tab, shift_del, focused) = pop_ctx.input(|i| {
                (
                    i.key_pressed(egui::Key::Escape),
                    i.key_pressed(egui::Key::Enter),
                    i.key_pressed(egui::Key::Tab),
                    i.key_pressed(egui::Key::ArrowDown),
                    i.key_pressed(egui::Key::ArrowUp),
                    i.modifiers.ctrl || i.modifiers.shift,
                    i.modifiers.shift && i.key_pressed(egui::Key::Delete),
                    i.focused,
                )
            });
            if shift_del {
                if let Some(sel) = self.quick_search_selected {
                    if let Some(item) = suggestions.get(sel) {
                        match &item.action {
                            SuggestionAction::SwitchTab(tid)
                                if matches!(item.kind, SuggestionKind::OpenTab) =>
                            {
                                close_tab_id = Some(*tid);
                            }
                            SuggestionAction::Navigate(u)
                                if matches!(item.kind, SuggestionKind::History) =>
                            {
                                deleted_history_url = Some(u.clone());
                            }
                            _ => {}
                        }
                    }
                }
            }
            if focused {
                self.quick_search_was_focused = true;
            }
            if esc || (self.quick_search_was_focused && !focused && !in_grace) {
                close_qs = true;
            } else if tab_key && site_lbl.is_some() {
                toggle_scope = true;
            } else if down && !suggestions.is_empty() {
                self.quick_search_selected = Some(match self.quick_search_selected {
                    Some(i) => (i + 1) % suggestions.len(),
                    None => 0,
                });
            } else if up && !suggestions.is_empty() {
                self.quick_search_selected = Some(match self.quick_search_selected {
                    Some(0) | None => suggestions.len() - 1,
                    Some(i) => i - 1,
                });
            }

            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let card_rect = pop_ctx.screen_rect();
                    let row = egui::Rect::from_min_size(
                        egui::pos2(card_rect.min.x + 14.0, card_rect.min.y),
                        egui::vec2((card_rect.width() - 28.0).max(200.0), top_h),
                    );
                    let b = egui::UiBuilder::new().max_rect(row);
                    ui.scope_builder(b, |ui| {
                        ui.horizontal_centered(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if site_active {
                                paint_real_favicon(
                                    ui.painter(),
                                    egui::pos2(ui.cursor().min.x + 9.0, row.center().y),
                                    18.0,
                                    current_url,
                                    focused_is_priv,
                                    &self.favicon_textures,
                                    &self.favicon_loader,
                                    &mut self.favicon_requested,
                                    p,
                                );
                                ui.add_space(22.0);
                            } else {
                                draw_search_icon(
                                    ui.painter(),
                                    egui::pos2(ui.cursor().min.x + 9.0, row.center().y),
                                    6.0,
                                    p.accent,
                                );
                                ui.add_space(20.0);
                            }

                            let badge_w = ((active_badge.chars().count() as f32) * 6.8 + 18.0)
                                .clamp(58.0, 128.0);
                            let (br, bresp) = ui.allocate_exact_size(
                                egui::vec2(badge_w, 24.0),
                                egui::Sense::click(),
                            );
                            if bresp.hovered() && site_lbl.is_some() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(br, 12.0, p.accent_soft);
                            ui.painter().text(
                                br.center(),
                                egui::Align2::CENTER_CENTER,
                                truncate_chars(&active_badge, 14),
                                egui::FontId::proportional(11.5),
                                p.accent,
                            );
                            if site_lbl.is_some()
                                && bresp
                                    .on_hover_text("Click or press Tab to switch Site / Google")
                                    .clicked()
                            {
                                toggle_scope = true;
                            }

                            let hint = if site_active {
                                format!("Search {active_badge}...")
                            } else {
                                format!("Search {} or enter URL...", self.state.search_engine.label())
                            };
                            let text_w = (ui.available_width()
                                - if self.quick_search_query.is_empty() { 58.0 } else { 80.0 })
                                .max(100.0);
                            let resp = ui.add_sized(
                                [text_w, 24.0],
                                egui::TextEdit::singleline(&mut self.quick_search_query)
                                    .frame(false)
                                    .font(egui::FontId::proportional(14.5))
                                    .clip_text(true)
                                    .hint_text(hint),
                            );
                            if self.quick_search_focus {
                                resp.request_focus();
                                self.quick_search_focus = false;
                            }
                            if !self.quick_search_query.is_empty() {
                                let (clr_r, clr_resp) = ui.allocate_exact_size(
                                    egui::vec2(20.0, 20.0),
                                    egui::Sense::click(),
                                );
                                if clr_resp.hovered() {
                                    pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                    ui.painter().rect_filled(clr_r, 6.0, p.surface_hover);
                                }
                                draw_close_x(ui.painter(), clr_r.center(), 3.2, p.ink_muted);
                                if clr_resp.on_hover_text("Clear query").clicked() {
                                    self.quick_search_query.clear();
                                    self.quick_search_focus = true;
                                }
                            }
                            if enter {
                                open_in_new_tab = mod_new_tab;
                                if let Some(sel) = self.quick_search_selected {
                                    if let Some(item) = suggestions.get(sel) {
                                        chosen_action = Some(item.action.clone());
                                    } else {
                                        submit_qs = true;
                                    }
                                } else if let Some(ans) = &cmd_answer {
                                    copy_cmd_answer = Some((ans.result.clone(), ans.copy_value.clone()));
                                } else {
                                    submit_qs = true;
                                }
                            }

                            let (gear_r, gear_resp) = ui.allocate_exact_size(
                                egui::vec2(22.0, 20.0),
                                egui::Sense::click(),
                            );
                            if gear_resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(gear_r, 6.0, p.surface_hover);
                            }
                            draw_settings_icon(
                                ui.painter(),
                                gear_r.center(),
                                SettingsIcon::General,
                                if gear_resp.hovered() { p.accent } else { p.ink_muted },
                            );
                            if gear_resp.on_hover_text("Customize Universal Search").clicked() {
                                open_customize = true;
                            }

                            let (esc_r, esc_resp) = ui.allocate_exact_size(
                                egui::vec2(32.0, 20.0),
                                egui::Sense::click(),
                            );
                            if esc_resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                esc_r,
                                6.0,
                                if esc_resp.hovered() {
                                    p.surface_hover
                                } else {
                                    p.surface
                                },
                            );
                            ui.painter().rect_stroke(
                                esc_r,
                                6.0,
                                egui::Stroke::new(0.8_f32, p.border),
                                egui::StrokeKind::Inside,
                            );
                            ui.painter().text(
                                esc_r.center(),
                                egui::Align2::CENTER_CENTER,
                                "Esc",
                                egui::FontId::proportional(10.0),
                                p.ink_muted,
                            );
                            if esc_resp.on_hover_text("Close (Esc)").clicked() {
                                close_qs = true;
                            }
                        });
                    });

                    if let Some(ans) = &cmd_answer {
                        ui.painter().line_segment(
                            [
                                egui::pos2(card_rect.min.x + 14.0, card_rect.min.y + top_h),
                                egui::pos2(card_rect.max.x - 14.0, card_rect.min.y + top_h),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );
                        let ans_rect = egui::Rect::from_min_size(
                            egui::pos2(card_rect.min.x + 10.0, card_rect.min.y + top_h + 6.0),
                            egui::vec2((card_rect.width() - 20.0).max(160.0), cmd_h - 12.0),
                        );
                        let ans_resp = ui.interact(
                            ans_rect,
                            egui::Id::new("vane_cmd_answer_card"),
                            egui::Sense::click(),
                        );
                        if ans_resp.hovered() {
                            pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        ui.painter().rect_filled(
                            ans_rect,
                            10.0,
                            if ans_resp.hovered() {
                                lerp_color(p.accent_soft, p.surface_hover, 0.25)
                            } else {
                                p.accent_soft
                            },
                        );
                        ui.painter().rect_stroke(
                            ans_rect,
                            10.0,
                            egui::Stroke::new(1.0_f32, p.accent.gamma_multiply(0.35)),
                            egui::StrokeKind::Inside,
                        );
                        let badge_label = match ans.kind {
                            CommandKind::Math => "Calc",
                            CommandKind::Unit => "Units",
                            CommandKind::Currency => "FX",
                        };
                        let kb = egui::Rect::from_min_size(
                            egui::pos2(ans_rect.min.x + 12.0, ans_rect.min.y + 8.0),
                            egui::vec2(42.0, 16.0),
                        );
                        ui.painter().rect_filled(kb, 8.0, p.accent);
                        ui.painter().text(
                            kb.center(),
                            egui::Align2::CENTER_CENTER,
                            badge_label,
                            egui::FontId::proportional(9.5),
                            p.accent_on,
                        );
                        ui.painter().text(
                            egui::pos2(ans_rect.min.x + 62.0, ans_rect.min.y + 16.0),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&ans.result, 36),
                            egui::FontId::proportional(17.5),
                            p.ink,
                        );
                        ui.painter().text(
                            egui::pos2(ans_rect.min.x + 12.0, ans_rect.max.y - 12.0),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&ans.subtitle, 64),
                            egui::FontId::proportional(11.0),
                            p.ink_muted,
                        );
                        ui.painter().text(
                            egui::pos2(ans_rect.max.x - 12.0, ans_rect.center().y),
                            egui::Align2::RIGHT_CENTER,
                            "Copy · Enter",
                            egui::FontId::proportional(10.5),
                            p.accent,
                        );
                        if ans_resp.clicked() {
                            copy_cmd_answer = Some((ans.result.clone(), ans.copy_value.clone()));
                        }
                    }

                    if !suggestions.is_empty() {
                        let list_top = card_rect.min.y + top_h + cmd_h;
                        ui.painter().line_segment(
                            [
                                egui::pos2(card_rect.min.x + 14.0, list_top),
                                egui::pos2(card_rect.max.x - 14.0, list_top),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );
                        let list_rect = egui::Rect::from_min_max(
                            egui::pos2(card_rect.min.x + 6.0, list_top + 4.0),
                            egui::pos2(card_rect.max.x - 6.0, card_rect.max.y - 6.0),
                        );
                        if let Some(act) = render_suggestion_rows(
                            ui,
                            pop_ctx,
                            list_rect,
                            &suggestions,
                            self.quick_search_selected,
                            p,
                            &mut deleted_history_url,
                            &mut close_tab_id,
                            &self.favicon_textures,
                            &self.favicon_loader,
                            &mut self.favicon_requested,
                        ) {
                            chosen_action = Some(act);
                        }
                    }
                });
        });

        if let Some((display_res, raw_val)) = copy_cmd_answer {
            ctx.copy_text(raw_val);
            self.quick_search_open = false;
            self.set_notice(format!("Copied {display_res}"), false);
        } else if let Some(tid) = close_tab_id {
            self.close_tab(tid);
            self.quick_search_selected = None;
        } else if let Some(del_u) = deleted_history_url {
            self.state.history.retain(|h| h.url != del_u);
            self.quick_search_selected = None;
            self.refresh_open_internal_tabs();
            self.persist();
        } else if open_customize {
            self.quick_search_open = false;
            self.settings_window_open = true;
            self.settings_section = SettingsSection::General;
        } else if toggle_scope {
            self.quick_search_site_scoped = !self.quick_search_site_scoped;
            self.quick_search_focus = true;
            self.quick_search_selected = None;
        } else if let Some(act) = chosen_action {
            self.quick_search_open = false;
            match act {
                SuggestionAction::Navigate(u) if open_in_new_tab => {
                    let id = self.open_new_tab_with_privacy(&u, true, focused_is_priv);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                }
                _ => self.execute_suggestion(focused_id, act, frame),
            }
        } else if submit_qs {
            let q = self.quick_search_query.trim().to_string();
            self.quick_search_open = false;
            if !q.is_empty() {
                // Support customizable shortcut prefixes like "yt rust", "gh egui", "rd windows"
                let mut shortcut_target: Option<String> = None;
                if let Some((prefix, rest)) = q.split_once(' ') {
                    let p_low = prefix.to_ascii_lowercase();
                    let rest_trim = rest.trim();
                    if !rest_trim.is_empty() {
                        if let Some((_, tpl)) = self
                            .state
                            .quick_search_shortcuts
                            .iter()
                            .find(|(k, _)| k.eq_ignore_ascii_case(&p_low))
                        {
                            let enc = vane_engine::suggest::percent_encode_query(rest_trim);
                            shortcut_target = Some(tpl.replace("{q}", &enc));
                        }
                    }
                }
                let target = shortcut_target.unwrap_or_else(|| {
                    resolve_quick_search_url(
                        current_url,
                        &q,
                        site_active,
                        self.state.search_engine,
                    )
                });
                if open_in_new_tab {
                    let id = self.open_new_tab_with_privacy(&target, true, focused_is_priv);
                    self.ensure_tab_loaded(id, frame, self.last_pane_rect);
                } else {
                    self.navigate_tab(focused_id, &target, frame);
                }
            }
        } else if close_qs {
            self.quick_search_open = false;
        }
    }

    /// Compact non-activating pill anchored at bottom-left of the webpage viewport while loading.
    fn render_loading_status_pill_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let Some(idx) = self.tab_index(focused_id) else {
            return;
        };
        let tab = &self.state.tabs[idx];
        let is_loading_web = tab.loading
            && !is_vane_url(&tab.url)
            && !tab.url.starts_with("chrome-extension://")
            && tab.url != "about:blank";
        if !is_loading_web {
            return;
        }
        if let Some(started) = self.tab_loading_since.get(&focused_id) {
            let elapsed = started.elapsed();
            if elapsed >= Duration::from_secs(7) && self.tab_load_retried.insert(focused_id) {
                self.tab_loading_since.insert(focused_id, Instant::now());
                self.reload_tab_fresh(focused_id, frame);
                return;
            }
            if elapsed >= Duration::from_secs(12) {
                self.state.tabs[idx].loading = false;
                self.tab_loading_since.remove(&focused_id);
                return;
            }
        } else {
            self.tab_loading_since.insert(focused_id, Instant::now());
        }

        let host = host_short(&self.state.tabs[idx].url);
        let label = format!("Loading {}", truncate_chars(&host, 24));
        let pill_w = (32.0 + (label.chars().count() as f32) * 6.5 + 14.0)
            .clamp(112.0, 240.0)
            .round();
        let pill_h = 28.0_f32;
        let pop_w = pill_w;
        let pop_h = pill_h;
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let vp_rect = self.last_viewport_logical_rect;
        let pop_x = (root_origin.x + vp_rect.min.x + 10.0).round();
        let pop_y = (root_origin.y + vp_rect.max.y - pop_h - 10.0).round();
        let dark = self.dark_mode();
        let border_rgb = theme::border_rgb_with_custom(
            self.state.theme,
            self.state.accent,
            &self.state.custom_accent_hex,
        );
        let spin_phase = (ctx.input(|i| i.time) as f32) * 7.0;

        let vp_id = egui::ViewportId::from_hash_of("vane_loading_status_pill");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Status")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_mouse_passthrough(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Status", dark, border_rgb);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let pill_rect = pop_ctx.screen_rect();
                    let center = egui::pos2(pill_rect.min.x + 15.0, pill_rect.center().y);
                    let r = 4.6_f32;
                    ui.painter().circle_stroke(
                        center,
                        r,
                        egui::Stroke::new(1.4_f32, p.border),
                    );
                    let pts: Vec<egui::Pos2> = (0..=10)
                        .map(|i| {
                            let a = spin_phase + (i as f32 / 10.0) * 2.4;
                            egui::pos2(center.x + a.cos() * r, center.y + a.sin() * r)
                        })
                        .collect();
                    ui.painter().add(egui::Shape::line(
                        pts,
                        egui::Stroke::new(1.6_f32, p.accent),
                    ));
                    ui.painter().text(
                        egui::pos2(pill_rect.min.x + 26.0, pill_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label.clone(),
                        egui::FontId::proportional(11.5),
                        p.ink_muted,
                    );
                });
        });
        ctx.request_repaint_after(Duration::from_millis(32));
    }

    /// Floating Download Notification Bar anchored bottom-right of the webpage viewport.
    fn render_download_toast_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let mut rows: Vec<DownloadEntry> = self
            .state
            .downloads
            .iter()
            .filter(|d| d.status == DownloadStatus::InProgress)
            .cloned()
            .collect();
        let active_count = rows.len();
        let mut toast_changed_at = Instant::now();
        if let Some((tid, changed_at)) = self.download_toast {
            toast_changed_at = changed_at;
            if !rows.iter().any(|r| r.id == tid) {
                if let Some(d) = self.state.downloads.iter().find(|d| d.id == tid) {
                    rows.insert(0, d.clone());
                }
            }
        }
        if rows.is_empty() {
            return;
        }
        let extra_more = rows.len().saturating_sub(3);
        rows.truncate(3);

        let card_w = 342.0_f32;
        let row_h = 46.0_f32;
        let hdr_h = 30.0_f32;
        let foot_h = if extra_more > 0 { 22.0 } else { 8.0 };
        let card_h = hdr_h + (rows.len() as f32) * row_h + foot_h;
        let pop_w = card_w;
        let pop_h = card_h;
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let vp_rect = self.last_viewport_logical_rect;
        let enter_t = motion::spring_t(ctx, egui::Id::new("dl_toast_enter"), true, 0.20);
        let pop_x = (root_origin.x + vp_rect.max.x - card_w - 14.0).round();
        let pop_y = (root_origin.y + vp_rect.max.y - card_h - 14.0 + (1.0 - enter_t) * 10.0).round();
        let dark = self.dark_mode();
        // Calm neutral hairline border (macOS/Safari aesthetic — never loud green/blue neon frame)
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];

        let mut hovered_toast = false;
        let mut dismiss = false;
        let mut open_history = false;
        let mut open_path: Option<String> = None;
        let mut reveal_path: Option<String> = None;

        let vp_id = egui::ViewportId::from_hash_of("vane_download_toast");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Download")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Download", dark, border_rgb);
            hovered_toast = pop_ctx.input(|i| i.pointer.hover_pos().is_some());
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::symmetric(14, 7)))
                .show(pop_ctx, |ui| {
                    // Clean minimal macOS-style header row
                    ui.horizontal(|ui| {
                        let hdr_lbl = if active_count >= 2 {
                            format!("{active_count} downloading")
                        } else if active_count == 1 {
                            "Downloading".to_string()
                        } else {
                            "Downloads".to_string()
                        };
                        ui.label(egui::RichText::new(hdr_lbl).size(11.4).strong().color(p.ink_muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                            if xresp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(xr, 9.0, p.surface_hover);
                            }
                            draw_close_x(ui.painter(), xr.center(), 2.8, if xresp.hovered() { p.ink } else { p.ink_muted });
                            if xresp.clicked() {
                                dismiss = true;
                            }
                            ui.add_space(6.0);
                            let h_lbl = ui.add(
                                egui::Label::new(
                                    egui::RichText::new("History")
                                        .size(11.2)
                                        .color(p.accent),
                                )
                                .sense(egui::Sense::click()),
                            );
                            if h_lbl.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if h_lbl.clicked() {
                                open_history = true;
                            }
                        });
                    });
                    ui.add_space(3.0);
                    let sep_r = ui.available_rect_before_wrap();
                    ui.painter().line_segment(
                        [egui::pos2(sep_r.min.x, sep_r.min.y), egui::pos2(sep_r.max.x, sep_r.min.y)],
                        egui::Stroke::new(1.0_f32, p.hairline),
                    );
                    ui.add_space(4.0);

                    let rw = ui.available_width();
                    for (idx, entry) in rows.iter().enumerate() {
                        let (r, row_resp) = ui.allocate_exact_size(egui::vec2(rw, row_h - 4.0), egui::Sense::hover());
                        if row_resp.hovered() {
                            ui.painter().rect_filled(r, 8.0, p.surface_hover.gamma_multiply(0.55));
                        }
                        if idx > 0 {
                            ui.painter().line_segment(
                                [egui::pos2(r.min.x + 38.0, r.min.y), egui::pos2(r.max.x, r.min.y)],
                                egui::Stroke::new(1.0_f32, p.hairline),
                            );
                        }
                        let ic_r = egui::Rect::from_center_size(egui::pos2(r.min.x + 15.0, r.center().y), egui::vec2(28.0, 28.0));
                        let ic_col = match entry.status {
                            DownloadStatus::Completed => p.shield_green,
                            DownloadStatus::Failed => p.error,
                            DownloadStatus::InProgress => p.accent,
                        };
                        ui.painter().rect_filled(ic_r, 8.0, ic_col.gamma_multiply(0.12));
                        draw_download_icon(ui.painter(), ic_r.center(), ic_col);

                        let text_left = r.min.x + 38.0;
                        let right_pad = if entry.status == DownloadStatus::Completed && !entry.path.is_empty() { 76.0 } else { 8.0 };
                        let max_c = ((r.width() - 38.0 - right_pad) / 6.3).floor().max(12.0) as usize;
                        ui.painter().text(
                            egui::pos2(text_left, r.min.y + 13.0),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&entry.filename, max_c),
                            egui::FontId::proportional(12.0),
                            p.ink,
                        );
                        let sub = match entry.status {
                            DownloadStatus::InProgress => {
                                let rx = format_bytes(entry.received_bytes);
                                if entry.total_bytes > 0 {
                                    format!("{rx} of {}", format_bytes(entry.total_bytes))
                                } else if !rx.is_empty() {
                                    format!("{rx} downloaded")
                                } else {
                                    "Starting...".to_string()
                                }
                            }
                            DownloadStatus::Failed => "Failed".to_string(),
                            DownloadStatus::Completed => {
                                let sz = format_bytes(entry.size_bytes);
                                if sz.is_empty() { "Completed".to_string() } else { format!("Completed · {sz}") }
                            }
                        };
                        ui.painter().text(
                            egui::pos2(text_left, r.min.y + 27.5),
                            egui::Align2::LEFT_CENTER,
                            sub,
                            egui::FontId::proportional(10.6),
                            p.ink_muted,
                        );

                        if entry.status == DownloadStatus::InProgress {
                            let tr = egui::Rect::from_min_size(
                                egui::pos2(text_left, r.max.y - 5.0),
                                egui::vec2((r.width() - 44.0).max(50.0), 2.8),
                            );
                            ui.painter().rect_filled(tr, 1.5, p.border);
                            let frac = if entry.total_bytes > 0 {
                                (entry.received_bytes as f32 / entry.total_bytes as f32).clamp(0.08, 0.98)
                            } else {
                                0.35 + ((pop_ctx.input(|i| i.time) as f32 * 0.7).sin().abs() * 0.35)
                            };
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(tr.min, egui::vec2(tr.width() * frac, 2.8)),
                                1.5,
                                p.accent,
                            );
                        } else if entry.status == DownloadStatus::Completed && !entry.path.is_empty() {
                            let open_r = egui::Rect::from_center_size(
                                egui::pos2(r.max.x - 52.0, r.center().y),
                                egui::vec2(40.0, 22.0),
                            );
                            let open_resp = ui.interact(open_r, ui.id().with(("dl_t_open", entry.id)), egui::Sense::click());
                            if open_resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(open_r, 6.0, p.accent_soft);
                            }
                            ui.painter().text(open_r.center(), egui::Align2::CENTER_CENTER, "Open", egui::FontId::proportional(11.2), p.accent);
                            if open_resp.clicked() {
                                open_path = Some(entry.path.clone());
                            }

                            let fld_r = egui::Rect::from_center_size(
                                egui::pos2(r.max.x - 16.0, r.center().y),
                                egui::vec2(24.0, 22.0),
                            );
                            let fld_resp = ui.interact(fld_r, ui.id().with(("dl_t_fld", entry.id)), egui::Sense::click());
                            if fld_resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(fld_r, 6.0, p.surface_hover);
                            }
                            icons::draw_folder_icon(ui.painter(), fld_r.center(), if fld_resp.hovered() { p.ink } else { p.ink_muted });
                            if fld_resp.on_hover_text("Show in folder").clicked() {
                                reveal_path = Some(entry.path.clone());
                            }
                        }
                        ui.add_space(2.0);
                    }
                    if extra_more > 0 {
                        ui.label(egui::RichText::new(format!("+{extra_more} more in Download History")).size(10.2).color(p.ink_muted));
                    }
                });
        });

        if open_history {
            self.download_toast = None;
            self.open_or_focus_internal_tab("vane://downloads", frame);
        } else if let Some(path) = open_path {
            open_downloaded_file(&path);
            if active_count == 0 {
                self.download_toast = None;
            }
        } else if let Some(path) = reveal_path {
            reveal_in_folder(&path);
        } else if dismiss {
            self.download_toast = None;
        } else if active_count == 0
            && !hovered_toast
            && toast_changed_at.elapsed() >= Duration::from_secs(8)
        {
            self.download_toast = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }
}

fn strip_title_badge(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix('(') {
        if let Some((num, after)) = rest.split_once(')') {
            if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit() || c == '+') {
                return after.trim().to_string();
            }
        }
    }
    trimmed.to_string()
}

#[allow(clippy::too_many_arguments)]
fn paint_real_favicon(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    url: &str,
    is_private: bool,
    textures: &HashMap<String, egui::TextureHandle>,
    loader: &FaviconLoader,
    requested: &mut BTreeSet<String>,
    p: theme::Palette,
) {
    if is_private {
        draw_private_icon(painter, center, p.accent);
        return;
    }
    if is_vane_url(url) {
        let low = url.trim().to_ascii_lowercase();
        match low.as_str() {
            "vane://history" => draw_clock_icon(painter, center, size * 0.34, p.accent),
            "vane://downloads" => draw_download_icon(painter, center, p.accent),
            "vane://settings" => draw_settings_icon(painter, center, SettingsIcon::General, p.accent),
            "vane://extensions" => {
                draw_settings_icon(painter, center, SettingsIcon::Extensions, p.accent)
            }
            "vane://inspector" => draw_code_icon(painter, center, p.accent),
            _ => draw_newtab_icon(painter, center, size, p.accent),
        }
        return;
    }
    if let Some(host) = extract_host(url) {
        if let Some(tex) = textures.get(&host) {
            let rect = egui::Rect::from_center_size(center, egui::vec2(size, size));
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(tex.id(), rect, uv, egui::Color32::WHITE);
            return;
        }
        if requested.insert(host.clone()) {
            loader.request(&host);
        }
    }
    draw_globe_icon(painter, center, size * 0.34, p.ink_muted);
}

/// Clean macOS / Safari-style animated pill toggle switch (38 x 22).
fn safari_toggle(
    ui: &mut egui::Ui,
    ctx: &egui::Context,
    id: egui::Id,
    on: &mut bool,
    p: theme::Palette,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(38.0, 22.0), egui::Sense::click());
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let mut changed = false;
    if resp.clicked() {
        *on = !*on;
        changed = true;
    }
    let t = motion::hover_t(ctx, id, *on);
    let track_col = lerp_color(p.border, p.accent, t);
    ui.painter().rect_filled(rect, 11.0, track_col);
    let knob_x = rect.min.x + 11.0 + t * 16.0;
    ui.painter().circle_filled(
        egui::pos2(knob_x, rect.center().y),
        8.5,
        egui::Color32::WHITE,
    );
    changed
}

impl VaneApp {
    /// Sleek floating rounded pill notice toast (replaces ugly full-width top banner).
    fn render_notice_toast_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let Some((msg, is_err)) = self.notice.clone() else {
            return;
        };
        let shown_at = self.notice_shown_at.unwrap_or_else(Instant::now);
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let vp_rect = self.last_viewport_logical_rect;
        let is_long = msg.chars().count() > 46;
        let expanded = is_long && self.notice_expanded;
        let est_w = if expanded {
            372.0_f32
        } else {
            ((msg.chars().count() as f32) * 6.8 + 86.0)
                .clamp(240.0, 392.0)
                .round()
        };
        let extra_lines = if expanded { ((msg.chars().count() as f32 / 46.0).ceil() as f32).clamp(2.0, 5.0) } else { 1.0 };
        let pop_h = if expanded { (28.0 + extra_lines * 16.0).round() } else { 42.0_f32 };
        let enter_t = motion::spring_t(ctx, egui::Id::new("notice_enter_anim"), true, 0.20);
        let pop_x = (root_origin.x + vp_rect.max.x - est_w - 14.0).round();
        let pop_y = (root_origin.y + vp_rect.min.y + 12.0 - (1.0 - enter_t) * 10.0).round();
        let accent_col = if is_err { p.error } else { p.accent };
        let border_rgb = [accent_col.r(), accent_col.g(), accent_col.b()];
        let dark = self.dark_mode();
        let mut hovered = false;
        let mut dismiss = false;
        let mut toggle_fold = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_notice_toast");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Notice")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(est_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Notice", dark, border_rgb);
            hovered = pop_ctx.input(|i| i.pointer.hover_pos().is_some());
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::symmetric(12, 9)))
                .show(pop_ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        ui.painter().circle_filled(ir.center(), 9.0, accent_col.gamma_multiply(0.16));
                        ui.painter().circle_filled(ir.center(), 3.6, accent_col);
                        let text_w = (ui.available_width() - if is_long { 48.0 } else { 24.0 }).max(90.0);
                        if expanded {
                            ui.add_sized(
                                [text_w, pop_h - 20.0],
                                egui::Label::new(egui::RichText::new(&msg).size(11.6).color(p.ink)).wrap(),
                            );
                        } else {
                            let max_c = (text_w / 6.3).floor().max(12.0) as usize;
                            ui.label(egui::RichText::new(truncate_chars(&msg, max_c)).size(11.8).color(p.ink));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (xr, xresp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                            if xresp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                ui.painter().rect_filled(xr, 10.0, p.surface_hover);
                            }
                            draw_close_x(ui.painter(), xr.center(), 3.0, if xresp.hovered() { p.ink } else { p.ink_muted });
                            if xresp.clicked() {
                                dismiss = true;
                            }
                            if is_long {
                                let (fr, fresp) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
                                if fresp.hovered() {
                                    pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                                    ui.painter().rect_filled(fr, 10.0, p.surface_hover);
                                }
                                draw_animated_chevron(ui.painter(), fr.center(), if expanded { 1.0 } else { 0.0 }, p.ink_muted);
                                if fresp.on_hover_text(if expanded { "Collapse" } else { "Expand details" }).clicked() {
                                    toggle_fold = true;
                                }
                            }
                        });
                    });
                });
        });
        if toggle_fold {
            self.notice_expanded = !self.notice_expanded;
        }

        let timeout = if is_err {
            Duration::from_secs(6)
        } else {
            Duration::from_millis(4200)
        };
        if dismiss || (!hovered && shown_at.elapsed() >= timeout) {
            self.notice = None;
            self.notice_shown_at = None;
        } else {
            ctx.request_repaint_after(Duration::from_millis(400));
        }
    }

    /// Floating Dynamic Island AI Pill (top-right of webpage viewport) + expandable Gemini Context Card.
    fn render_ai_island_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        if !self.state.enable_vane_ai
            || self.fullscreen_tab.is_some()
            || self.quick_search_open
            || self.settings_window_open
            || self.circle_search_frame.is_some()
            || (!self.ai_bar_open && !self.ai_island_open)
            || !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            self.ai_popup_hovered = false;
            self.ai_popup_focused = false;
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let vp_rect = self.last_viewport_logical_rect;
        if vp_rect.width() < 320.0 || vp_rect.height() < 160.0 {
            return;
        }

        let top_offset = if self.notice.is_some() { 54.0 } else { 12.0 };
        let (pop_w, pop_h) = if self.ai_island_open {
            (336.0_f32, 268.0_f32)
        } else {
            (116.0_f32, 30.0_f32)
        };
        let pop_x = (root_origin.x + vp_rect.max.x - pop_w - 14.0).round();
        let pop_y = (root_origin.y + vp_rect.min.y + top_offset).round();
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];

        let active_title = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].title.clone())
            .unwrap_or_else(|| "Active Tab".to_string());
        let active_url = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].url.clone())
            .unwrap_or_default();
        let open_tab_count = self.state.tabs.iter().filter(|t| !t.is_private).count();

        let mut toggle_expand = false;
        let mut do_circle_search = false;
        let mut do_read_page = false;
        let mut do_ask_tab = false;
        let mut do_share_all_tabs = false;
        let mut do_open_side = false;
        let mut do_open_lens = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_ai_island");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane AI")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        let mut pop_hovered_now = false;
        let mut pop_focused_now = false;
        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane AI", dark, border_rgb);
            pop_hovered_now = pop_ctx.input(|i| i.pointer.hover_pos().is_some());
            pop_focused_now = pop_ctx.input(|i| i.focused);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated))
                .show(pop_ctx, |ui| {
                    let card = pop_ctx.screen_rect();
                    if !self.ai_island_open {
                        // Compact Dynamic Island pill: [Sparkle Vane AI] | [Circle Lens]
                        let main_r = egui::Rect::from_min_max(
                            card.min,
                            egui::pos2(card.max.x - 34.0, card.max.y),
                        );
                        let lens_r = egui::Rect::from_min_max(
                            egui::pos2(card.max.x - 34.0, card.min.y),
                            card.max,
                        );
                        let mresp = ui.interact(main_r, egui::Id::new("ai_isl_open"), egui::Sense::click());
                        let lresp = ui.interact(lens_r, egui::Id::new("ai_isl_lens"), egui::Sense::click());
                        if mresp.hovered() || lresp.hovered() {
                            pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if mresp.hovered() {
                            ui.painter().rect_filled(main_r, 0.0, p.surface_hover);
                        }
                        if lresp.hovered() {
                            ui.painter().rect_filled(lens_r, 0.0, p.surface_hover);
                        }
                        draw_sparkle_icon(
                            ui.painter(),
                            egui::pos2(main_r.min.x + 17.0, main_r.center().y),
                            5.2,
                            p.accent,
                        );
                        ui.painter().text(
                            egui::pos2(main_r.min.x + 28.0, main_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            "Vane AI",
                            egui::FontId::proportional(11.4),
                            p.ink,
                        );
                        ui.painter().line_segment(
                            [
                                egui::pos2(lens_r.min.x, card.min.y + 7.0),
                                egui::pos2(lens_r.min.x, card.max.y - 7.0),
                            ],
                            egui::Stroke::new(1.0_f32, p.hairline),
                        );
                        draw_lens_icon(
                            ui.painter(),
                            lens_r.center(),
                            if lresp.hovered() { p.accent } else { p.ink_muted },
                        );
                        let is_hov = pop_ctx.input(|i| i.pointer.hover_pos().is_some());
                        if is_hov {
                            self.ai_island_hover_at = Some(Instant::now());
                        }
                        if mresp.on_hover_text("Hover or click for Vane AI").clicked() {
                            toggle_expand = true;
                        }
                        if lresp.on_hover_text("Circle to Search").clicked() {
                            do_circle_search = true;
                        }
                    } else {
                        let inner = card.shrink(12.0);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
                            ui.horizontal(|ui| {
                                draw_sparkle_icon(
                                    ui.painter(),
                                    ui.cursor().min + egui::vec2(8.0, 9.0),
                                    5.5,
                                    p.accent,
                                );
                                ui.add_space(18.0);
                                ui.label(egui::RichText::new("Vane AI").size(13.5).strong().color(p.ink));
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if widgets::vane_chip_button(ui, pop_ctx, "×", false, p).clicked() {
                                        toggle_expand = true;
                                    }
                                    if widgets::vane_chip_button(ui, pop_ctx, "Side Panel", false, p).clicked() {
                                        do_open_side = true;
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            egui::Frame::new()
                                .fill(p.surface)
                                .stroke(egui::Stroke::new(1.0_f32, p.border))
                                .corner_radius(egui::CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.set_width(ui.available_width());
                                    ui.label(
                                        egui::RichText::new(truncate_chars(&active_title, 34))
                                            .size(12.0)
                                            .strong()
                                            .color(p.ink),
                                    );
                                    ui.label(
                                        egui::RichText::new(host_short(&active_url))
                                            .size(10.8)
                                            .color(p.ink_muted),
                                    );
                                    if !self.ai_island_ctx_snippet.is_empty()
                                        && self.ai_island_ctx_url == active_url
                                    {
                                        ui.add_space(4.0);
                                        ui.label(
                                            egui::RichText::new(truncate_chars(
                                                &self.ai_island_ctx_snippet,
                                                120,
                                            ))
                                            .size(10.4)
                                            .color(p.ink_muted),
                                        );
                                    }
                                    ui.add_space(6.0);
                                    ui.horizontal(|ui| {
                                        if widgets::vane_chip_button(ui, pop_ctx, "Read Page", false, p).clicked() {
                                            do_read_page = true;
                                        }
                                        if widgets::vane_chip_button(ui, pop_ctx, "Ask Gemini", true, p).clicked() {
                                            do_ask_tab = true;
                                        }
                                        if widgets::vane_chip_button(ui, pop_ctx, &format!("All Tabs ({open_tab_count})"), false, p).clicked() {
                                            do_share_all_tabs = true;
                                        }
                                    });
                                });
                            ui.add_space(8.0);
                            let (csr, cs_resp) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 34.0),
                                egui::Sense::click(),
                            );
                            if cs_resp.hovered() {
                                pop_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            ui.painter().rect_filled(
                                csr,
                                10.0,
                                if cs_resp.hovered() {
                                    lerp_color(p.accent, egui::Color32::WHITE, 0.12)
                                } else {
                                    p.accent
                                },
                            );
                            draw_lens_icon(
                                ui.painter(),
                                egui::pos2(csr.min.x + 20.0, csr.center().y),
                                p.accent_on,
                            );
                            ui.painter().text(
                                egui::pos2(csr.min.x + 34.0, csr.center().y),
                                egui::Align2::LEFT_CENTER,
                                "Circle to Search on this page",
                                egui::FontId::proportional(12.2),
                                p.accent_on,
                            );
                            if cs_resp.clicked() {
                                do_circle_search = true;
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                if widgets::vane_chip_button(ui, pop_ctx, "Open Vane Lens", false, p).clicked() {
                                    do_open_lens = true;
                                }
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.label(
                                        egui::RichText::new("Active tab context ready")
                                            .size(10.0)
                                            .color(p.ink_muted),
                                    );
                                });
                            });
                        });
                    }
                });
        });

        self.ai_popup_hovered = pop_hovered_now;
        self.ai_popup_focused = pop_focused_now;
        if toggle_expand {
            self.ai_island_open = !self.ai_island_open;
            if self.ai_island_open && !is_vane_url(&active_url) {
                self.engine.request_page_context(focused_id);
            }
        } else if do_circle_search {
            self.start_circle_to_search(frame, ctx);
        } else if do_read_page {
            self.engine.request_page_context(focused_id);
        } else if do_ask_tab {
            let mut prompt = format!("Active Tab: {active_title}\nURL: {active_url}");
            if !self.ai_island_ctx_snippet.is_empty() && self.ai_island_ctx_url == active_url {
                prompt.push_str("\n\nPage excerpt:\n");
                prompt.push_str(&self.ai_island_ctx_snippet);
            }
            ctx.copy_text(prompt);
            self.ai_island_open = false;
            self.state.ai_panel_open = true;
            self.ai_panel_url = GEMINI_URL.to_string();
            self.set_notice("Active tab context copied — press Ctrl+V in Gemini.", false);
            self.persist();
        } else if do_share_all_tabs {
            let mut summary = String::from("Open Browser Tabs:\n");
            for t in self.state.tabs.iter().filter(|t| !t.is_private) {
                summary.push_str(&format!("- {} ({})\n", t.title, t.url));
            }
            ctx.copy_text(summary);
            self.ai_island_open = false;
            self.state.ai_panel_open = true;
            self.ai_panel_url = GEMINI_URL.to_string();
            self.set_notice("Open tabs copied — press Ctrl+V in Gemini.", false);
            self.persist();
        } else if do_open_side {
            self.ai_island_open = false;
            self.state.ai_panel_open = true;
            self.ai_panel_url = GEMINI_URL.to_string();
            self.persist();
        } else if do_open_lens {
            self.ai_island_open = false;
            self.state.ai_panel_open = true;
            self.ai_panel_url = GOOGLE_LENS_URL.to_string();
            self.persist();
        }
    }

    /// True Android-style freehand Circle to Search overlay over frozen webpage pixels.
    fn render_circle_to_search_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        let Some(captured) = self.circle_search_frame.clone() else {
            return;
        };
        let Some(tex) = self.circle_search_tex.clone() else {
            self.circle_search_frame = None;
            return;
        };
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let vp_rect = self.last_viewport_logical_rect;
        let pop_w = vp_rect.width().max(320.0).round();
        let pop_h = vp_rect.height().max(240.0).round();
        let pop_x = (root_origin.x + vp_rect.min.x).round();
        let pop_y = (root_origin.y + vp_rect.min.y).round();
        let dark = self.dark_mode();
        let border_rgb = [p.accent.r(), p.accent.g(), p.accent.b()];

        let mut cancel = false;
        let mut redraw = false;
        let mut action: Option<u8> = None; // 1 = Lens, 2 = Gemini, 3 = Copy

        let vp_id = egui::ViewportId::from_hash_of("vane_circle_search");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Circle to Search")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |ov_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Circle to Search", dark, border_rgb);
            if ov_ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(0))
                .show(ov_ctx, |ui| {
                    let full = ov_ctx.screen_rect();
                    let resp = ui.allocate_rect(full, egui::Sense::click_and_drag());
                    if self.circle_search_selection.is_none() {
                        ov_ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
                    }
                    // Frozen live page backdrop + subtle dark scrim
                    ui.painter().image(
                        tex.id(),
                        full,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );
                    ui.painter().rect_filled(
                        full,
                        0.0,
                        egui::Color32::from_rgba_unmultiplied(10, 14, 24, 110),
                    );

                    // Capture freehand lasso stroke when no selection finalized
                    if self.circle_search_selection.is_none() {
                        if resp.drag_started() {
                            self.circle_search_points.clear();
                            if let Some(pos) = resp.interact_pointer_pos() {
                                self.circle_search_points.push(pos);
                            }
                        } else if resp.dragged() {
                            if let Some(pos) = resp.interact_pointer_pos() {
                                if self
                                    .circle_search_points
                                    .last()
                                    .is_none_or(|prev| prev.distance(pos) >= 3.0)
                                {
                                    self.circle_search_points.push(pos);
                                }
                            }
                        } else if resp.drag_stopped() && self.circle_search_points.len() >= 3 {
                            let mut min_x = f32::MAX;
                            let mut min_y = f32::MAX;
                            let mut max_x = f32::MIN;
                            let mut max_y = f32::MIN;
                            for pt in &self.circle_search_points {
                                min_x = min_x.min(pt.x);
                                min_y = min_y.min(pt.y);
                                max_x = max_x.max(pt.x);
                                max_y = max_y.max(pt.y);
                            }
                            if max_x - min_x >= 16.0 && max_y - min_y >= 16.0 {
                                let sel_rect = egui::Rect::from_min_max(
                                    egui::pos2(min_x.max(full.min.x), min_y.max(full.min.y)),
                                    egui::pos2(max_x.min(full.max.x), max_y.min(full.max.y)),
                                );
                                let sx = captured.width as f32 / full.width().max(1.0);
                                let sy = captured.height as f32 / full.height().max(1.0);
                                let x0 = ((sel_rect.min.x - full.min.x) * sx).round().max(0.0) as u32;
                                let y0 = ((sel_rect.min.y - full.min.y) * sy).round().max(0.0) as u32;
                                let x1 = ((sel_rect.max.x - full.min.x) * sx).round().max(1.0) as u32;
                                let y1 = ((sel_rect.max.y - full.min.y) * sy).round().max(1.0) as u32;
                                if let Ok((png, rgba, cw, ch)) =
                                    crop_captured_to_png_bytes(&captured, x0, y0, x1, y1)
                                {
                                    self.circle_search_selection =
                                        Some((sel_rect, png, rgba, cw, ch));
                                }
                            }
                        }
                    }

                    // Draw clear cutout for finalized selection
                    if let Some((sel_r, _, _, _, _)) = &self.circle_search_selection {
                        let uv = egui::Rect::from_min_max(
                            egui::pos2(
                                (sel_r.min.x - full.min.x) / full.width().max(1.0),
                                (sel_r.min.y - full.min.y) / full.height().max(1.0),
                            ),
                            egui::pos2(
                                (sel_r.max.x - full.min.x) / full.width().max(1.0),
                                (sel_r.max.y - full.min.y) / full.height().max(1.0),
                            ),
                        );
                        ui.painter().image(tex.id(), *sel_r, uv, egui::Color32::WHITE);
                        ui.painter().rect_stroke(
                            *sel_r,
                            10.0,
                            egui::Stroke::new(2.5_f32, egui::Color32::from_rgb(0x60, 0xA5, 0xFA)),
                            egui::StrokeKind::Outside,
                        );

                        // Floating action pill below selection
                        let bar_w = 340.0_f32;
                        let bar_h = 38.0_f32;
                        let bx = (sel_r.center().x - bar_w * 0.5)
                            .clamp(full.min.x + 12.0, full.max.x - bar_w - 12.0);
                        let by = if sel_r.max.y + bar_h + 16.0 <= full.max.y {
                            sel_r.max.y + 12.0
                        } else {
                            (sel_r.min.y - bar_h - 12.0).max(full.min.y + 52.0)
                        };
                        let bar_r = egui::Rect::from_min_size(egui::pos2(bx, by), egui::vec2(bar_w, bar_h));
                        paint_elevated_pill(ui.painter(), bar_r, 19.0, p.surface_elevated, p.border, 0.7);
                        ui.scope_builder(egui::UiBuilder::new().max_rect(bar_r.shrink2(egui::vec2(10.0, 4.0))), |ui| {
                            ui.horizontal_centered(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                if ui.button("Google Lens").clicked() {
                                    action = Some(1);
                                }
                                if ui.button("Ask Gemini").clicked() {
                                    action = Some(2);
                                }
                                if ui.button("Copy").clicked() {
                                    action = Some(3);
                                }
                                if ui.small_button("Redraw").clicked() {
                                    redraw = true;
                                }
                            });
                        });
                    }

                    // Draw freehand glowing lasso trail
                    if self.circle_search_points.len() >= 2 && self.circle_search_selection.is_none() {
                        ui.painter().add(egui::Shape::line(
                            self.circle_search_points.clone(),
                            egui::Stroke::new(6.0_f32, egui::Color32::from_rgba_unmultiplied(59, 130, 246, 120)),
                        ));
                        ui.painter().add(egui::Shape::line(
                            self.circle_search_points.clone(),
                            egui::Stroke::new(2.5_f32, egui::Color32::WHITE),
                        ));
                    }

                    // Top floating instruction pill
                    let tip_r = egui::Rect::from_center_size(
                        egui::pos2(full.center().x, full.min.y + 28.0),
                        egui::vec2(316.0, 32.0),
                    );
                    paint_elevated_pill(
                        ui.painter(),
                        tip_r,
                        16.0,
                        egui::Color32::from_rgb(0x16, 0x1A, 0x24),
                        egui::Color32::from_rgb(0x3B, 0x45, 0x5E),
                        0.6,
                    );
                    ui.painter().text(
                        egui::pos2(tip_r.center().x - 12.0, tip_r.center().y),
                        egui::Align2::CENTER_CENTER,
                        "Circle or drag over anything · Esc to cancel",
                        egui::FontId::proportional(11.6),
                        egui::Color32::WHITE,
                    );
                    let cx_r = egui::Rect::from_center_size(
                        egui::pos2(tip_r.max.x - 16.0, tip_r.center().y),
                        egui::vec2(20.0, 20.0),
                    );
                    let cx_resp = ui.interact(cx_r, egui::Id::new("cs_close_btn"), egui::Sense::click());
                    draw_close_x(ui.painter(), cx_r.center(), 3.2, egui::Color32::WHITE);
                    if cx_resp.clicked() {
                        cancel = true;
                    }
                });
        });

        if redraw {
            self.circle_search_points.clear();
            self.circle_search_selection = None;
        } else if let Some(act) = action {
            if let Some((_, png_bytes, rgba, cw, ch)) = self.circle_search_selection.take() {
                let _ = copy_rgba_to_windows_clipboard(&rgba, cw, ch);
                match act {
                    1 => {
                        // Auto-submit cropped PNG directly to Google Lens via multipart POST form inside AI Side Panel!
                        let b64 = vane_engine::capture::encode_base64(&png_bytes);
                        let post_html = format!(
                            r#"<!DOCTYPE html><html><body style="font-family:system-ui;display:flex;align-items:center;justify-content:center;height:100vh;margin:0;background:#F5F5F7;color:#1D1D1F;"><div style="text-align:center;"><p style="font-size:14px;font-weight:600;">Searching with Vane Lens...</p><p style="font-size:12px;color:#6E6E73;">Analyzing circled region</p></div><form id="f" method="POST" action="https://lens.google.com/v3/upload" enctype="multipart/form-data"><input type="file" name="encoded_image" id="inp" style="display:none;"></form><script>(function(){{ const bin = atob('{b64}'); const arr = new Uint8Array(bin.length); for(let i=0;i<bin.length;i++) arr[i]=bin.charCodeAt(i); const file = new File([arr], 'vane-lens.png', {{type:'image/png'}}); const dt = new DataTransfer(); dt.items.add(file); document.getElementById('inp').files = dt.files; document.getElementById('f').submit(); }})();</script></body></html>"#
                        );
                        self.pending_lens_post_html = Some(post_html);
                        self.state.ai_panel_open = true;
                        self.ai_panel_url = GOOGLE_LENS_URL.to_string();
                        self.set_notice("Vane Lens is searching your selection...", false);
                    }
                    2 => {
                        self.state.ai_panel_open = true;
                        self.ai_panel_url = GEMINI_URL.to_string();
                        self.set_notice("Selection copied — press Ctrl+V in Gemini.", false);
                    }
                    _ => {
                        self.set_notice("Selected region copied to clipboard.", false);
                    }
                }
            }
            self.circle_search_frame = None;
            self.circle_search_tex = None;
            self.circle_search_points.clear();
        } else if cancel {
            self.circle_search_frame = None;
            self.circle_search_tex = None;
            self.circle_search_points.clear();
            self.circle_search_selection = None;
        }
    }
    /// Docked in-window Chromium DevTools (Elements/Styles/Console/Sources/Network/
    /// Performance/Memory/Application) with automatic fallback on `vane://` internal pages.
    fn render_docked_devtools(
        &mut self,
        ui: &mut egui::Ui,
        ctx: &egui::Context,
        rect: egui::Rect,
        p: theme::Palette,
        focused_id: u64,
        frame: &eframe::Frame,
    ) {
        ui.painter().rect_filled(rect, 10.0, p.surface_elevated);
        ui.painter().rect_stroke(rect, 10.0, egui::Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);

        let header_h = 32.0_f32;
        let header_r = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), header_h)).shrink2(egui::vec2(10.0, 4.0));
        let body_r = egui::Rect::from_min_max(egui::pos2(rect.min.x + 2.0, rect.min.y + header_h), egui::pos2(rect.max.x - 2.0, rect.max.y - 2.0));
        let active_url = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].url.clone())
            .unwrap_or_default();
        let ppp = ctx.pixels_per_point();
        let dt_px = ContentRect::from_logical(body_r.min.x, body_r.min.y, body_r.width(), body_r.height(), ppp);
        let live_cdp = self.engine.sync_docked_devtools(frame, focused_id, true, dt_px, &active_url, self.dark_mode());

        ui.scope_builder(egui::UiBuilder::new().max_rect(header_r), |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("vEngine DevTools").size(12.0).strong().color(p.ink));
                ui.add_space(6.0);
                if live_cdp {
                    ui.label(egui::RichText::new("Chrome Inspect").size(10.2).strong().color(p.accent));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::vane_chip_button(ui, ctx, "×", false, p).clicked() {
                        self.devtools_open = false;
                        self.engine.hide_docked_devtools();
                    }
                    if widgets::vane_chip_button(ui, ctx, "Pop Out", false, p).clicked() {
                        self.devtools_open = false;
                        self.engine.pop_out_devtools();
                    }
                    if widgets::vane_chip_button(
                        ui,
                        ctx,
                        if self.state.devtools_dock_bottom { "Dock Right" } else { "Dock Bottom" },
                        false,
                        p,
                    )
                    .clicked()
                    {
                        self.state.devtools_dock_bottom = !self.state.devtools_dock_bottom;
                        self.persist();
                    }
                    if !live_cdp && widgets::vane_chip_button(ui, ctx, "Refresh", false, p).clicked() {
                        self.engine.request_devtools_snapshot(focused_id);
                    }
                });
            });
        });

        if live_cdp {
            return;
        }

        let inner = body_r.shrink2(egui::vec2(10.0, 6.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
            ui.horizontal(|ui| {
                for (i, lbl) in [(0usize, "Elements"), (1, "Console"), (2, "Network"), (3, "Storage"), (4, "Source")] {
                    if widgets::vane_chip_button(ui, ctx, lbl, self.devtools_tab == i, p).clicked() {
                        self.devtools_tab = i;
                        if matches!(i, 0 | 3 | 4) {
                            self.engine.request_devtools_snapshot(focused_id);
                        }
                    }
                }
            });
            ui.separator();
            let body_h = (ui.available_height() - if self.devtools_tab == 1 { 34.0 } else { 4.0 }).max(60.0);
            egui::ScrollArea::vertical()
                .max_height(body_h)
                .show(ui, |ui| {
                    match self.devtools_tab {
                        0 => {
                            let txt = if self.devtools_dom.is_empty() {
                                "Click Refresh to inspect the live DOM tree."
                            } else {
                                &self.devtools_dom
                            };
                            ui.add(egui::Label::new(egui::RichText::new(txt).monospace().size(10.8).color(p.ink)).selectable(true));
                        }
                        1 => {
                            if self.devtools_logs.is_empty() {
                                ui.label(egui::RichText::new("Console ready — console.log / errors appear here.").size(11.0).color(p.ink_muted));
                            }
                            for (lvl, msg) in &self.devtools_logs {
                                let col = match lvl.as_str() {
                                    "error" => p.error,
                                    "warn" => p.warning,
                                    _ => p.ink,
                                };
                                ui.label(egui::RichText::new(format!("[{lvl}] {msg}")).monospace().size(10.8).color(col));
                            }
                        }
                        2 => {
                            if self.devtools_net.is_empty() {
                                ui.label(egui::RichText::new("Listening for fetch / XHR requests...").size(11.0).color(p.ink_muted));
                            }
                            for (method, url, status, ms) in &self.devtools_net {
                                let col = if *status >= 400 || *status == 0 { p.error } else { p.shield_green };
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(format!("{method} {status} {ms}ms")).monospace().size(10.5).color(col));
                                    ui.label(egui::RichText::new(truncate_chars(url, 72)).monospace().size(10.5).color(p.ink_muted));
                                });
                            }
                        }
                        3 => {
                            let txt = if self.devtools_storage.is_empty() {
                                "Click Refresh to inspect localStorage & cookies."
                            } else {
                                &self.devtools_storage
                            };
                            ui.add(egui::Label::new(egui::RichText::new(txt).monospace().size(10.8).color(p.ink)).selectable(true));
                        }
                        _ => {
                            let txt = if self.devtools_source.is_empty() {
                                "Click Refresh to view page HTML source."
                            } else {
                                &self.devtools_source
                            };
                            ui.add(egui::Label::new(egui::RichText::new(txt).monospace().size(10.5).color(p.ink)).selectable(true));
                        }
                    }
                });
            if self.devtools_tab == 1 {
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 62.0).max(120.0);
                    let resp = ui.add_sized(
                        [w, 24.0],
                        egui::TextEdit::singleline(&mut self.devtools_eval_input)
                            .font(egui::FontId::monospace(11.2))
                            .hint_text("Evaluate JS in active tab..."),
                    );
                    let enter = resp.lost_focus() && ctx.input(|i| i.key_pressed(egui::Key::Enter));
                    if (enter || widgets::vane_chip_button(ui, ctx, "Run", true, p).clicked())
                        && !self.devtools_eval_input.trim().is_empty()
                    {
                        let code = self.devtools_eval_input.clone();
                        self.devtools_eval_input.clear();
                        self.engine.eval_devtools(focused_id, &code);
                    }
                });
            }
        });
    }

    /// Unclipped floating preview card for collapsed-rail tabs and controls.
    fn render_hover_preview_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        rail_w: f32,
    ) {
        if !self.state.enable_tab_previews
            || self.tab_action_menu.is_some()
            || self.rail_more_open
            || self.acoustics_popover_open
            || self.shield_popover_open
            || self.settings_window_open
            || self.top_bar_open
            || self.context_menu.is_some()
            || self.fullscreen_tab.is_some()
            || !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            self.hover_preview_key = None;
            self.hover_preview_since = None;
            return;
        }
        let Some(prev) = self.hover_preview.clone() else {
            self.hover_preview_key = None;
            self.hover_preview_since = None;
            return;
        };
        let key = format!("{:?}|{}", prev.tab_id, prev.title);
        if self.hover_preview_key.as_deref() != Some(key.as_str()) {
            self.hover_preview_key = Some(key);
            if self.hover_preview_since.is_none() {
                self.hover_preview_since = Some(Instant::now());
            }
        }
        let dwell = Duration::from_millis(380);
        let elapsed = self
            .hover_preview_since
            .map(|t| t.elapsed())
            .unwrap_or(Duration::ZERO);
        if elapsed < dwell {
            ctx.request_repaint_after(dwell - elapsed);
            return;
        }
        let thumb_tex = prev
            .tab_id
            .and_then(|id| self.tab_thumbnails.get(&id).cloned());
        let show_thumb = prev.tab_id.is_some() && thumb_tex.is_some();
        let is_tab_card = show_thumb;
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let root_h = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.height())
            .unwrap_or(720.0);
        let pop_w = if is_tab_card { 264.0_f32 } else { 228.0_f32 };
        let pop_h = if is_tab_card { 196.0_f32 } else { 52.0_f32 };
        let pop_x = (root_origin.x + rail_w + 8.0).round();
        let pop_y = (root_origin.y + prev.anchor_y)
            .clamp(root_origin.y + 8.0, root_origin.y + (root_h - pop_h - 8.0).max(8.0))
            .round();
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];
        let vp_id = egui::ViewportId::from_hash_of("vane_hover_preview");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Preview")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));
        ctx.show_viewport_immediate(vp_id, builder, |pv_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Preview", dark, border_rgb);
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::symmetric(10, 9)))
                .show(pv_ctx, |ui| {
                    ui.horizontal(|ui| {
                        if is_tab_card && !prev.url.is_empty() {
                            let (ir, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                            paint_real_favicon(
                                ui.painter(),
                                ir.center(),
                                14.5,
                                &prev.url,
                                prev.badge == Some("Private"),
                                &self.favicon_textures,
                                &self.favicon_loader,
                                &mut self.favicon_requested,
                                p,
                            );
                        }
                        ui.label(
                            egui::RichText::new(truncate_chars(&prev.title, if is_tab_card { 22 } else { 26 }))
                                .size(12.2)
                                .strong()
                                .color(p.ink),
                        );
                        if let Some(badge) = prev.badge {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let (br, _) = ui.allocate_exact_size(egui::vec2(46.0, 16.0), egui::Sense::hover());
                                ui.painter().rect_filled(br, 8.0, p.accent_soft);
                                ui.painter().text(
                                    br.center(),
                                    egui::Align2::CENTER_CENTER,
                                    badge,
                                    egui::FontId::proportional(9.5),
                                    p.accent,
                                );
                            });
                        }
                    });
                    let ram_txt = prev.tab_id.and_then(|id| {
                        let t = self.state.tabs.iter().find(|x| x.id == id)?;
                        if t.suspended {
                            Some("Sleep".to_string())
                        } else {
                            self.tab_ram_mb.get(&id).copied().filter(|&m| m >= 1.0).map(|m| format!("{m:.0} MB"))
                        }
                    });
                    let sub_line = if let Some(rt) = ram_txt {
                        format!("{} · {rt}", truncate_chars(&prev.subtitle, 24))
                    } else {
                        truncate_chars(&prev.subtitle, 34)
                    };
                    ui.label(
                        egui::RichText::new(sub_line)
                            .size(10.4)
                            .color(p.ink_muted),
                    );
                    if is_tab_card {
                        ui.add_space(6.0);
                        let (tr, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 126.0), egui::Sense::hover());
                        ui.painter().rect_filled(tr, 8.0, p.surface);
                        if let Some(tex) = &thumb_tex {
                            ui.painter().image(
                                tex.id(),
                                tr,
                                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                                egui::Color32::WHITE,
                            );
                        } else {
                            let c = tr.center();
                            if !prev.url.is_empty() {
                                paint_real_favicon(
                                    ui.painter(),
                                    c + egui::vec2(0.0, -8.0),
                                    32.0,
                                    &prev.url,
                                    prev.badge == Some("Private"),
                                    &self.favicon_textures,
                                    &self.favicon_loader,
                                    &mut self.favicon_requested,
                                    p,
                                );
                            }
                            ui.painter().text(
                                c + egui::vec2(0.0, 22.0),
                                egui::Align2::CENTER_CENTER,
                                truncate_chars(&prev.subtitle, 28),
                                egui::FontId::proportional(10.2),
                                p.ink_muted,
                            );
                        }
                        ui.painter().rect_stroke(tr, 8.0, egui::Stroke::new(1.0_f32, p.border), egui::StrokeKind::Inside);
                    }
                });
        });
    }

    /// Right-click mouse context menu for hover address bar suggestion rows.
    fn render_suggest_context_menu_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let Some((act, pos)) = self.top_bar_sug_menu.clone() else {
            return;
        };
        let pop_w = 228.0_f32;
        let pop_h = 166.0_f32;
        let in_grace = self
            .top_bar_sug_menu_opened_at
            .is_some_and(|t| t.elapsed() < Duration::from_millis(180));
        let mut close_menu = false;
        let mut picked_mode: Option<SuggestionOpenMode> = None;
        let dark = self.dark_mode();
        let border_rgb = [p.accent.r(), p.accent.g(), p.accent.b()];
        let vp_id = egui::ViewportId::from_hash_of("vane_suggest_ctx_menu");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Suggest Menu")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pos.x.round(), pos.y.round()))
            .with_inner_size(egui::vec2(pop_w, pop_h));
        ctx.show_viewport_immediate(vp_id, builder, |m_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Suggest Menu", dark, border_rgb);
            let (esc, foc) = m_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if foc {
                self.top_bar_sug_menu_was_focused = true;
            }
            if esc || (self.top_bar_sug_menu_was_focused && !foc && !in_grace) {
                close_menu = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(6)))
                .show(m_ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (lbl, mode) in [
                        ("Open in Current Tab", SuggestionOpenMode::CurrentTab),
                        ("Open in New Tab", SuggestionOpenMode::NewTab),
                        ("Open in Split View", SuggestionOpenMode::SplitView),
                        ("Open in Vane Veil", SuggestionOpenMode::PrivateTab),
                        ("Copy Address", SuggestionOpenMode::CopyUrl),
                    ] {
                        let (r, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::click());
                        let ht = motion::snappy_hover_t(m_ctx, resp.id.with("sctx_h"), resp.hovered());
                        if resp.hovered() {
                            m_ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
                            ui.painter().rect_filled(r, 7.0, p.accent_soft);
                        }
                        ui.painter().text(
                            egui::pos2(r.min.x + 12.0, r.center().y),
                            egui::Align2::LEFT_CENTER,
                            lbl,
                            egui::FontId::proportional(12.2),
                            lerp_color(p.ink, p.accent, ht),
                        );
                        if resp.clicked() {
                            picked_mode = Some(mode);
                        }
                    }
                });
        });
        if let Some(mode) = picked_mode {
            if mode == SuggestionOpenMode::CopyUrl {
                let u = match &act {
                    SuggestionAction::Navigate(u) => u.clone(),
                    SuggestionAction::Search(q) => {
                        normalize_input_url_with_engine(q, self.state.search_engine)
                    }
                    SuggestionAction::SwitchTab(tid) => self
                        .tab_index(*tid)
                        .map(|i| self.state.tabs[i].url.clone())
                        .unwrap_or_default(),
                };
                if !u.is_empty() {
                    ctx.copy_text(u);
                }
            }
            self.execute_suggestion_mode(focused_id, act, mode, frame);
        } else if close_menu {
            self.top_bar_sug_menu = None;
        }
    }

    /// Clean QR Code share modal popup.
    fn render_qr_popup_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let Some(url) = self.qr_popup_url.clone() else {
            return;
        };
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or_else(|| egui::Rect::from_min_size(egui::pos2(120.0, 80.0), egui::vec2(1200.0, 760.0)));
        let pop_w = 276.0_f32;
        let pop_h = 316.0_f32;
        let pop_x = (root_rect.center().x - pop_w * 0.5).round();
        let pop_y = (root_rect.center().y - pop_h * 0.5).round();
        let mut close_qr = false;
        let vp_id = egui::ViewportId::from_hash_of("vane_qr_popup");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane QR Code")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];
        ctx.show_viewport_immediate(vp_id, builder, |q_ctx, _class| {
            configure_child_popup_frame(frame, "Vane QR Code", dark, border_rgb);
            if q_ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                close_qr = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(16)))
                .show(q_ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new("Share Link").size(14.0).strong().color(p.ink));
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new(truncate_chars(&url, 38)).size(11.0).color(p.ink_muted));
                        ui.add_space(10.0);
                        let qr_url = format!(
                            "https://api.qrserver.com/v1/create-qr-code/?size=180x180&data={}",
                            vane_engine::suggest::percent_encode_query(&url)
                        );
                        ui.label(egui::RichText::new("Ready to scan or copy:").size(11.0).color(p.ink_muted));
                        ui.add_space(6.0);
                        if widgets::apple_primary_button(ui, q_ctx, "Open Scannable QR Tab", p).clicked() {
                            self.pending_ctx_action = Some(PendingContextAction::OpenUrl { url: qr_url, is_private: false });
                            close_qr = true;
                        }
                        ui.add_space(6.0);
                        if widgets::apple_button(ui, q_ctx, "Copy URL", p).clicked() {
                            ctx.copy_text(url.clone());
                            self.set_notice("URL copied to clipboard.", false);
                            close_qr = true;
                        }
                        ui.add_space(6.0);
                        if widgets::apple_button(ui, q_ctx, "Close", p).clicked() {
                            close_qr = true;
                        }
                    });
                });
        });
        if close_qr {
            self.qr_popup_url = None;
        }
    }
    /// Floating Vane Acoustics popover anchored beside the collapsed hover rail.
    fn render_acoustics_popover_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let pop_w = 324.0_f32;
        let pop_h = 360.0_f32;
        let root_h = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.height())
            .unwrap_or(720.0);
        let anchor_off = if self.state.sidebar_open {
            self.state.sidebar_width + 14.0
        } else {
            48.0
        };
        let pop_x = (root_origin.x + anchor_off).round();
        let pop_y = (root_origin.y + (root_h - pop_h - 56.0).max(48.0)).round();
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];
        let mut close_pop = false;
        let mut open_full_eq = false;
        let mut changed = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_acoustics_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Acoustics")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |pop_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Acoustics", dark, border_rgb);
            let in_grace = self
                .acoustics_opened_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(320));
            let (esc, focused) = pop_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused && !in_grace {
                self.acoustics_was_focused = true;
            }
            if esc || (self.acoustics_was_focused && !focused && !in_grace) {
                close_pop = true;
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(14)))
                .show(pop_ctx, |ui| {
                    ui.horizontal(|ui| {
                        let (ir, _) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::hover());
                        draw_acoustics_icon(ui.painter(), ir.center(), 14.0, p.accent);
                        ui.label(egui::RichText::new("Vane Acoustics").size(13.5).strong().color(p.ink));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::vane_chip_button(ui, pop_ctx, "×", false, p).clicked() {
                                close_pop = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    let w = ui.available_width();
                    // Live 16-band FFT spectrum visualizer + EQ response curve
                    let (vis_r, _) = ui.allocate_exact_size(egui::vec2(w, 108.0), egui::Sense::hover());
                    draw_acoustics_visualizer(
                        ui.painter(),
                        vis_r,
                        &self.audio_viz_bands,
                        &self.audio_viz_peaks,
                        &self.state.audio_eq_bands,
                        self.state.audio_boost_pct,
                        self.state.audio_spatial_mode,
                        p,
                    );
                    if self.audio_viz_active || self.audio_live_level > 0.012 {
                        pop_ctx.request_repaint_after(Duration::from_millis(16));
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Output Boost")
                                .size(11.6)
                                .strong()
                                .color(p.ink),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let db = 20.0 * ((self.state.audio_boost_pct as f32 / 100.0).max(0.01)).log10();
                            ui.label(
                                egui::RichText::new(format!("{}% · +{:.1} dB", self.state.audio_boost_pct, db))
                                    .size(10.8)
                                    .color(p.accent),
                            );
                        });
                    });
                    let mut bf = self.state.audio_boost_pct as f32;
                    if widgets::apple_slider(ui, pop_ctx, egui::Id::new("pop_ac_boost"), &mut bf, 100.0..=400.0, w, p) {
                        self.state.audio_boost_pct = ((bf / 10.0).round() * 10.0).clamp(100.0, 400.0) as u16;
                        changed = true;
                    }
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for pct in [100u16, 150, 200, 300] {
                            if widgets::vane_chip_button(ui, pop_ctx, &format!("{pct}%"), self.state.audio_boost_pct == pct, p).clicked() {
                                self.state.audio_boost_pct = pct;
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(8.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                        for mode in AudioSpatialMode::ALL {
                            if widgets::audio_mode_chip(ui, pop_ctx, mode, self.state.audio_spatial_mode == mode, true, p).clicked() {
                                self.state.audio_spatial_mode = mode;
                                if let Some(preset) = mode.preset_eq_bands() {
                                    self.state.audio_eq_bands = preset;
                                }
                                changed = true;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if widgets::vane_accent_pill_button(ui, pop_ctx, "10-Band EQ", true, p).clicked() {
                            open_full_eq = true;
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let mut ap = self.state.auto_pip_on_switch;
                            if safari_toggle(ui, pop_ctx, egui::Id::new("pop_ac_pip"), &mut ap, p) {
                                self.state.auto_pip_on_switch = ap;
                                self.persist();
                            }
                            ui.label(egui::RichText::new("Auto-PiP").size(10.8).color(p.ink_muted));
                        });
                    });
                });
        });

        if changed {
            self.sync_sonic_all();
            self.persist();
        }
        if open_full_eq {
            self.acoustics_popover_open = false;
            self.acoustics_was_focused = false;
            self.settings_window_open = true;
            self.settings_section = SettingsSection::Media;
        } else if close_pop {
            self.acoustics_popover_open = false;
            self.acoustics_was_focused = false;
        }
    }

    /// Native uBlock Origin Lite / Vane Shield floating dashboard popover.
    /// Features current site host, 4-step filtering mode slider, element zapper,
    /// custom CSS filter picker, popup auto-blocker toggle, and uBOL dashboard gear.
    fn render_shield_popover_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
        focused_id: u64,
    ) {
        if !is_vane_process_foreground()
            || ctx.input(|i| i.viewport().minimized.unwrap_or(false))
        {
            return;
        }
        let cur_url = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].url.clone())
            .unwrap_or_default();
        let tab_blocked = self
            .tab_index(focused_id)
            .map(|i| self.state.tabs[i].blocked_count)
            .unwrap_or(0);
        let host = host_short(&cur_url).to_ascii_lowercase();
        let host_label = if host.is_empty() || is_vane_url(&cur_url) {
            "Vane Internal".to_string()
        } else {
            host.clone()
        };
        let is_web = !host.is_empty() && !is_vane_url(&cur_url) && host != "about";
        let mut mode: u8 = if is_web {
            self.state
                .shield_site_modes
                .get(&host)
                .copied()
                .unwrap_or(self.state.shield_default_mode)
        } else {
            self.state.shield_default_mode
        };
        let site_counts = if is_web {
            self.state
                .shield_site_stats
                .get(&host)
                .copied()
                .unwrap_or([0; 4])
        } else {
            [0; 4]
        };

        let root_origin = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.min)
            .unwrap_or(egui::pos2(120.0, 80.0));
        let root_w = ctx
            .input(|i| i.viewport().inner_rect)
            .map(|r| r.width())
            .unwrap_or(1120.0);
        let pop_w = 290.0_f32;
        let pop_h = 338.0_f32;
        let pop_x = if self.state.sidebar_open {
            (root_origin.x + 14.0).round()
        } else {
            (root_origin.x + (root_w - pop_w) * 0.5).round()
        };
        let pop_y = (root_origin.y + 52.0).round();
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];
        let mut close_pop = false;
        let mut do_zap = false;
        let mut do_pick = false;
        let mut open_settings_priv = false;
        let mut open_shield_dash = false;
        let mut mode_changed = false;

        let vp_id = egui::ViewportId::from_hash_of("vane_shield_popover");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Shield")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(false)
            .with_taskbar(false)
            .with_active(true)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(egui::pos2(pop_x, pop_y))
            .with_inner_size(egui::vec2(pop_w, pop_h));

        ctx.show_viewport_immediate(vp_id, builder, |sp_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Shield", dark, border_rgb);
            let in_grace = self
                .shield_opened_at
                .is_some_and(|t| t.elapsed() < Duration::from_millis(320));
            let (esc, focused) = sp_ctx.input(|i| (i.key_pressed(egui::Key::Escape), i.focused));
            if focused && !in_grace {
                self.shield_was_focused = true;
            }
            if esc || (self.shield_was_focused && !focused && !in_grace) {
                close_pop = true;
            }

            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(p.surface_elevated).inner_margin(egui::Margin::same(14)))
                .show(sp_ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Vane Shield").size(13.5).strong().color(p.ink));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let badge_txt = format!("{tab_blocked} blocked");
                            let br = ui.allocate_exact_size(egui::vec2(72.0, 19.0), egui::Sense::hover()).0;
                            ui.painter().rect_filled(br, 9.5, p.accent_soft);
                            ui.painter().text(br.center(), egui::Align2::CENTER_CENTER, badge_txt, egui::FontId::proportional(9.8), p.accent);
                        });
                    });
                    ui.label(egui::RichText::new(truncate_chars(&host_label, 34)).size(11.0).color(p.ink_muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        for (lbl, cnt) in [
                            ("Ads", site_counts[0]),
                            ("Trackers", site_counts[1]),
                            ("Popups", site_counts[2]),
                        ] {
                            let r = ui.allocate_exact_size(egui::vec2(82.0, 34.0), egui::Sense::hover()).0;
                            ui.painter().rect_filled(r, 8.0, p.surface_hover);
                            ui.painter().text(
                                egui::pos2(r.center().x, r.min.y + 11.5),
                                egui::Align2::CENTER_CENTER,
                                format!("{cnt}"),
                                egui::FontId::proportional(12.2),
                                p.ink,
                            );
                            ui.painter().text(
                                egui::pos2(r.center().x, r.min.y + 25.0),
                                egui::Align2::CENTER_CENTER,
                                lbl,
                                egui::FontId::proportional(9.6),
                                p.ink_muted,
                            );
                        }
                    });
                    ui.add_space(10.0);

                    let sl_w = ui.available_width();
                    let (track_r, track_resp) = ui.allocate_exact_size(egui::vec2(sl_w, 28.0), egui::Sense::click_and_drag());
                    let seg_w = track_r.width() / 4.0;
                    for step in 0..4u8 {
                        let sr = egui::Rect::from_min_size(
                            egui::pos2(track_r.min.x + step as f32 * seg_w, track_r.center().y - 6.0),
                            egui::vec2(seg_w - 2.0, 12.0),
                        );
                        let filled = step <= mode && mode > 0;
                        ui.painter().rect_filled(sr, 3.0, if filled { p.accent } else { p.surface_hover });
                    }
                    let thumb_x = track_r.min.x + (mode as f32 + 0.5) * seg_w;
                    let thumb = egui::Rect::from_center_size(egui::pos2(thumb_x, track_r.center().y), egui::vec2(26.0, 26.0));
                    ui.painter().rect_filled(thumb, 6.0, if mode == 0 { p.ink_muted } else { p.accent });
                    if track_resp.clicked() || track_resp.dragged() {
                        if let Some(pos) = track_resp.interact_pointer_pos() {
                            let new_m = (((pos.x - track_r.min.x) / seg_w).floor().clamp(0.0, 3.0)) as u8;
                            if new_m != mode {
                                mode = new_m;
                                mode_changed = true;
                            }
                        }
                    }
                    ui.add_space(3.0);
                    let mode_name = ShieldMode::from_u8(mode).label();
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(format!("Mode: {mode_name}")).size(12.2).strong().color(p.accent));
                    });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(5.0);
                    ui.label(egui::RichText::new("On this website").size(10.8).color(p.ink_muted));
                    ui.add_space(3.0);
                    if ui.add_sized([sl_w, 27.0], egui::Button::new("Pick Element (Hide Forever)").frame(false)).clicked() {
                        do_pick = true;
                    }
                    if ui.add_sized([sl_w, 27.0], egui::Button::new("Zap Element (Temporary)").frame(false)).clicked() {
                        do_zap = true;
                    }
                    if ui.add_sized([sl_w, 27.0], egui::Button::new("Privacy Settings").frame(false)).clicked() {
                        open_settings_priv = true;
                    }
                    ui.add_space(5.0);
                    ui.separator();
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        let mut bp = self.state.block_ad_popups;
                        if safari_toggle(ui, sp_ctx, egui::Id::new("pop_sh_popup_blk"), &mut bp, p) {
                            self.state.block_ad_popups = bp;
                            self.sync_vane_shield_engine();
                            self.persist();
                        }
                        ui.label(egui::RichText::new("Block popups").size(11.4).color(p.ink));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if widgets::vane_chip_button(ui, sp_ctx, "Shield Dashboard", false, p).clicked() {
                                open_shield_dash = true;
                            }
                        });
                    });
                });
        });

        if mode_changed && is_web {
            self.state.shield_site_modes.insert(host.clone(), mode);
            self.sync_vane_shield_engine();
            self.persist();
            self.reload_tab_fresh(focused_id, frame);
            self.set_notice(
                format!("Vane Shield ({host}): {}", ShieldMode::from_u8(mode).label()),
                false,
            );
        }
        if do_zap {
            self.shield_popover_open = false;
            self.shield_was_focused = false;
            if let Some(ref cef) = self.cef_osr {
                if cef.has_tab(focused_id) {
                    cef.exec_js(
                        focused_id,
                        "(function(){var o=document.createElement('div');o.style.cssText='position:fixed;pointer-events:none;border:2px solid #A594F9;background:rgba(165,148,249,.16);z-index:2147483647;';document.body.appendChild(o);function mv(e){var r=e.target.getBoundingClientRect();o.style.left=r.left+'px';o.style.top=r.top+'px';o.style.width=r.width+'px';o.style.height=r.height+'px';}function cl(e){e.preventDefault();e.stopPropagation();e.target.remove();end();}function kd(e){if(e.key==='Escape')end();}function end(){o.remove();document.removeEventListener('mousemove',mv,true);document.removeEventListener('click',cl,true);document.removeEventListener('keydown',kd,true);}document.addEventListener('mousemove',mv,true);document.addEventListener('click',cl,true);document.addEventListener('keydown',kd,true);})();",
                    );
                } else {
                    self.engine.start_element_zapper(focused_id);
                }
            } else {
                self.engine.start_element_zapper(focused_id);
            }
        } else if do_pick {
            self.shield_popover_open = false;
            self.shield_was_focused = false;
            if let Some(ref cef) = self.cef_osr {
                if cef.has_tab(focused_id) {
                    cef.exec_js(
                        focused_id,
                        "(function(){var o=document.createElement('div');o.style.cssText='position:fixed;pointer-events:none;border:2px solid #34D399;background:rgba(52,211,153,.16);z-index:2147483647;';document.body.appendChild(o);function selOf(el){if(el.id)return '#'+CSS.escape(el.id);var s=el.tagName.toLowerCase();var cls=(el.className&&typeof el.className==='string')?el.className.trim().split(/\\s+/).slice(0,2).filter(Boolean).map(function(c){return '.'+CSS.escape(c);}).join(''):'';return s+cls;}function mv(e){var r=e.target.getBoundingClientRect();o.style.left=r.left+'px';o.style.top=r.top+'px';o.style.width=r.width+'px';o.style.height=r.height+'px';}function cl(e){e.preventDefault();e.stopPropagation();var sel=selOf(e.target);console.log('__VANE_PICK__:'+sel);e.target.style.setProperty('display','none','important');end();}function kd(e){if(e.key==='Escape')end();}function end(){o.remove();document.removeEventListener('mousemove',mv,true);document.removeEventListener('click',cl,true);document.removeEventListener('keydown',kd,true);}document.addEventListener('mousemove',mv,true);document.addEventListener('click',cl,true);document.addEventListener('keydown',kd,true);})();",
                    );
                } else {
                    self.engine.start_element_picker(focused_id);
                }
            } else {
                self.engine.start_element_picker(focused_id);
            }
        } else if open_shield_dash {
            self.shield_popover_open = false;
            self.shield_was_focused = false;
            let id = self.open_new_tab("vane://shield", true);
            self.ensure_tab_loaded(id, frame, self.last_pane_rect);
        } else if open_settings_priv {
            self.shield_popover_open = false;
            self.shield_was_focused = false;
            self.settings_window_open = true;
            self.settings_section = SettingsSection::Privacy;
            self.set_notice(format!("Opened Privacy & Shield for {host_label}."), false);
        } else if close_pop {
            self.shield_popover_open = false;
            self.shield_was_focused = false;
        }
    }

    /// Floating AlwaysOnTop **Vane Picture-in-Picture (PiP)** window for CEF OSR video tabs.
    fn render_pip_viewport(
        &mut self,
        ctx: &egui::Context,
        p: theme::Palette,
        frame: &eframe::Frame,
    ) {
        let Some(pip_id) = self.pip_tab_id else {
            return;
        };
        if self.tab_index(pip_id).is_none() || self.cef_osr.as_ref().is_none_or(|c| !c.has_tab(pip_id)) {
            self.pip_tab_id = None;
            return;
        }
        let ppp = ctx.pixels_per_point().max(1.0);
        let root_rect = ctx
            .input(|i| i.viewport().inner_rect)
            .unwrap_or(egui::Rect::from_min_size(egui::pos2(120.0, 80.0), egui::vec2(1200.0, 760.0)));
        let init_w = self.pip_size.x.clamp(240.0, 960.0);
        let init_h = self.pip_size.y.clamp(135.0, 540.0);
        let init_pos = egui::pos2(
            (root_rect.max.x - init_w - 24.0).max(40.0).round(),
            (root_rect.max.y - init_h - 32.0).max(40.0).round(),
        );
        let minfo = self.tab_media.get(&pip_id).cloned().unwrap_or_default();
        let tab_title = if !minfo.title.trim().is_empty() {
            minfo.title.clone()
        } else {
            self.tab_index(pip_id)
                .map(|i| self.state.tabs[i].title.clone())
                .unwrap_or_else(|| "Vane PiP".to_string())
        };
        let dark = self.dark_mode();
        let border_rgb = [p.border.r(), p.border.g(), p.border.b()];

        // Ensure CEF OSR stays sized to PiP viewport dimensions at crisp native DPI.
        let pip_url_priv = self
            .tab_index(pip_id)
            .map(|i| (self.state.tabs[i].url.clone(), self.state.tabs[i].is_private));
        if let (Some((pu, pp)), Some(ref mut cef)) = (pip_url_priv, self.cef_osr.as_mut()) {
            cef.ensure_tab(pip_id, &pu, pp, init_w, init_h, ppp);
        }
        let target_px_w = (init_w * ppp).round().max(1.0) as usize;
        let target_px_h = (init_h * ppp).round().max(1.0) as usize;
        // Refresh texture frame for PiP tab (even when main tab is hidden)
        let last_gen = self.cef_textures.get(&pip_id).map(|(_, g)| *g).unwrap_or(0);
        if let Some(upd) = self.cef_osr.as_ref().and_then(|c| {
            c.take_frame_update_into(pip_id, last_gen, &mut self.cef_upload_scratch)
        }) {
            match upd {
                CefFrameUpdate::Partial {
                    x,
                    y,
                    width,
                    height,
                    generation,
                } => {
                    let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
                    let can_patch = width > 0
                        && height > 0
                        && self.cef_upload_scratch.len() == expected
                        && self.cef_textures.get(&pip_id).is_some_and(|(tex, _)| {
                            let [tw, th] = tex.size();
                            (x as usize) + (width as usize) <= tw && (y as usize) + (height as usize) <= th
                        });
                    if can_patch {
                        let [tw, th] = self.cef_textures.get(&pip_id).map(|(t, _)| t.size()).unwrap_or([0, 0]);
                        let opts = if tw.abs_diff(target_px_w) <= 2 && th.abs_diff(target_px_h) <= 2 {
                            egui::TextureOptions::NEAREST
                        } else {
                            egui::TextureOptions::LINEAR
                        };
                        let sub = egui::ColorImage::from_rgba_unmultiplied(
                            [width as usize, height as usize],
                            &self.cef_upload_scratch,
                        );
                        if let Some((tex, g)) = self.cef_textures.get_mut(&pip_id) {
                            tex.set_partial([x as usize, y as usize], sub, opts);
                            *g = generation;
                        }
                    } else if let Some((fw, fh, full_rgba, fgen)) = self
                        .cef_osr
                        .as_ref()
                        .and_then(|c| c.take_frame_if_updated(pip_id, 0))
                    {
                        let fexp = (fw as usize).saturating_mul(fh as usize).saturating_mul(4);
                        if fw > 0 && fh > 0 && full_rgba.len() == fexp {
                            let opts = if (fw as usize).abs_diff(target_px_w) <= 2
                                && (fh as usize).abs_diff(target_px_h) <= 2
                            {
                                egui::TextureOptions::NEAREST
                            } else {
                                egui::TextureOptions::LINEAR
                            };
                            let img = egui::ColorImage::from_rgba_unmultiplied(
                                [fw as usize, fh as usize],
                                &full_rgba,
                            );
                            if let Some((tex, g)) = self.cef_textures.get_mut(&pip_id) {
                                tex.set(img, opts);
                                *g = fgen;
                            }
                        }
                    }
                }
                CefFrameUpdate::Full {
                    width,
                    height,
                    generation,
                } => {
                    let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
                    if width > 0 && height > 0 && self.cef_upload_scratch.len() == expected {
                        let opts = if (width as usize).abs_diff(target_px_w) <= 2
                            && (height as usize).abs_diff(target_px_h) <= 2
                        {
                            egui::TextureOptions::NEAREST
                        } else {
                            egui::TextureOptions::LINEAR
                        };
                        let img = egui::ColorImage::from_rgba_unmultiplied(
                            [width as usize, height as usize],
                            &self.cef_upload_scratch,
                        );
                        if let Some((tex, g)) = self.cef_textures.get_mut(&pip_id) {
                            tex.set(img, opts);
                            *g = generation;
                        } else {
                            let tex = ctx.load_texture(
                                format!("cef_osr_tab_{pip_id}"),
                                img,
                                opts,
                            );
                            self.cef_textures.insert(pip_id, (tex, generation));
                        }
                    }
                }
            }
        }
        let tex_id_opt = self.cef_textures.get(&pip_id).map(|(t, _)| t.id());

        let mut close_pip = false;
        let mut back_to_tab = false;
        let mut do_play = false;
        let mut do_prev = false;
        let mut do_next = false;
        let mut do_mute = false;
        let mut seek_ratio: Option<f64> = None;
        let mut new_size: Option<egui::Vec2> = None;

        let vp_id = egui::ViewportId::from_hash_of("vane_pip_window");
        let builder = egui::ViewportBuilder::default()
            .with_title("Vane Picture-in-Picture")
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(true)
            .with_taskbar(false)
            .with_window_level(egui::WindowLevel::AlwaysOnTop)
            .with_position(init_pos)
            .with_inner_size(egui::vec2(init_w, init_h))
            .with_min_inner_size(egui::vec2(240.0, 135.0));

        ctx.show_viewport_immediate(vp_id, builder, |vp_ctx, _class| {
            configure_child_popup_frame(frame, "Vane Picture-in-Picture", dark, border_rgb);
            if vp_ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.viewport().close_requested()) {
                close_pip = true;
            }
            if let Some(ir) = vp_ctx.input(|i| i.viewport().inner_rect) {
                if ir.width() >= 180.0 && ir.height() >= 100.0 {
                    new_size = Some(ir.size());
                }
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(egui::Color32::BLACK).inner_margin(0))
                .show(vp_ctx, |ui| {
                    let rect = ui.max_rect();
                    if let Some(tid) = tex_id_opt {
                        ui.painter().image(
                            tid,
                            rect,
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    }
                    let bg_resp = ui.interact(
                        rect,
                        ui.id().with("pip_video_surface"),
                        egui::Sense::click_and_drag(),
                    );
                    let pointer_in = vp_ctx.input(|i| i.pointer.hover_pos().is_some_and(|pos| rect.contains(pos)));
                    if bg_resp.drag_started() {
                        vp_ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    } else if bg_resp.clicked() {
                        do_play = true;
                    }
                    if pointer_in {
                        // Subtle top & bottom gradient scrims (pure video when not hovered)
                        let top_r = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), 38.0));
                        let bot_r = egui::Rect::from_min_max(
                            egui::pos2(rect.min.x, rect.max.y - 38.0),
                            rect.max,
                        );
                        ui.painter().rect_filled(top_r, 0.0, egui::Color32::from_black_alpha(112));
                        ui.painter().rect_filled(bot_r, 0.0, egui::Color32::from_black_alpha(112));

                        let drag_r = egui::Rect::from_min_max(
                            top_r.min,
                            egui::pos2((top_r.max.x - 76.0).max(top_r.min.x), top_r.max.y),
                        );
                        let drag_resp = ui.interact(
                            drag_r,
                            ui.id().with("pip_top_drag"),
                            egui::Sense::click_and_drag(),
                        );
                        if drag_resp.drag_started() {
                            vp_ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                        }
                        let max_title_chars = ((rect.width() - 96.0).max(60.0) / 6.5) as usize;
                        ui.painter().text(
                            egui::pos2(top_r.min.x + 12.0, top_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            truncate_chars(&tab_title, max_title_chars.max(10)),
                            egui::FontId::proportional(11.4),
                            egui::Color32::from_white_alpha(238),
                        );

                        // Top-right circular glass buttons (8px apart, zero overlap)
                        let close_cx = rect.max.x - 19.0;
                        let back_cx = close_cx - 34.0;
                        let top_cy = rect.min.y + 19.0;

                        let back_r = egui::Rect::from_center_size(
                            egui::pos2(back_cx, top_cy),
                            egui::vec2(26.0, 26.0),
                        );
                        let back_resp = ui
                            .interact(back_r, ui.id().with("pip_back"), egui::Sense::click())
                            .on_hover_text("Back to Tab")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            back_r.center(),
                            13.0,
                            if back_resp.hovered() {
                                p.accent
                            } else {
                                egui::Color32::from_black_alpha(150)
                            },
                        );
                        draw_open_tab_icon(ui.painter(), back_r.center(), egui::Color32::WHITE);
                        if back_resp.clicked() {
                            back_to_tab = true;
                        }

                        let close_r = egui::Rect::from_center_size(
                            egui::pos2(close_cx, top_cy),
                            egui::vec2(26.0, 26.0),
                        );
                        let close_resp = ui
                            .interact(close_r, ui.id().with("pip_close"), egui::Sense::click())
                            .on_hover_text("Close Picture-in-Picture")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            close_r.center(),
                            13.0,
                            if close_resp.hovered() {
                                egui::Color32::from_rgb(220, 38, 38)
                            } else {
                                egui::Color32::from_black_alpha(150)
                            },
                        );
                        draw_close_x(ui.painter(), close_r.center(), 4.0, egui::Color32::WHITE);
                        if close_resp.clicked() {
                            close_pip = true;
                        }

                        // Centered floating transport cluster (Apple Safari / Arc style)
                        let cx = rect.center().x;
                        let cy = rect.center().y;
                        let prev_r = egui::Rect::from_center_size(
                            egui::pos2(cx - 52.0, cy),
                            egui::vec2(32.0, 32.0),
                        );
                        let prev_resp = ui
                            .interact(prev_r, ui.id().with("pip_prev"), egui::Sense::click())
                            .on_hover_text("Previous")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            prev_r.center(),
                            16.0,
                            if prev_resp.hovered() {
                                egui::Color32::from_black_alpha(190)
                            } else {
                                egui::Color32::from_black_alpha(132)
                            },
                        );
                        draw_prev_track_icon(ui.painter(), prev_r.center(), egui::Color32::WHITE);
                        if prev_resp.clicked() {
                            do_prev = true;
                        }

                        let pp_r = egui::Rect::from_center_size(
                            egui::pos2(cx, cy),
                            egui::vec2(44.0, 44.0),
                        );
                        let pp_resp = ui
                            .interact(pp_r, ui.id().with("pip_pp"), egui::Sense::click())
                            .on_hover_text(if minfo.playing { "Pause" } else { "Play" })
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            pp_r.center(),
                            22.0,
                            if pp_resp.hovered() {
                                p.accent
                            } else {
                                egui::Color32::from_black_alpha(164)
                            },
                        );
                        if minfo.playing {
                            draw_pause_icon(ui.painter(), pp_r.center(), egui::Color32::WHITE);
                        } else {
                            draw_play_icon(ui.painter(), pp_r.center(), egui::Color32::WHITE);
                        }
                        if pp_resp.clicked() {
                            do_play = true;
                        }

                        let next_r = egui::Rect::from_center_size(
                            egui::pos2(cx + 52.0, cy),
                            egui::vec2(32.0, 32.0),
                        );
                        let next_resp = ui
                            .interact(next_r, ui.id().with("pip_next"), egui::Sense::click())
                            .on_hover_text("Next")
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            next_r.center(),
                            16.0,
                            if next_resp.hovered() {
                                egui::Color32::from_black_alpha(190)
                            } else {
                                egui::Color32::from_black_alpha(132)
                            },
                        );
                        draw_next_track_icon(ui.painter(), next_r.center(), egui::Color32::WHITE);
                        if next_resp.clicked() {
                            do_next = true;
                        }

                        // Slim bottom scrubber + mute pill (zero collision)
                        let sc_y = rect.max.y - 16.0;
                        let seek_r = egui::Rect::from_min_max(
                            egui::pos2(rect.min.x + 14.0, sc_y - 2.0),
                            egui::pos2((rect.max.x - 46.0).max(rect.min.x + 40.0), sc_y + 2.0),
                        );
                        let seek_resp = ui
                            .interact(
                                seek_r.expand2(egui::vec2(0.0, 7.0)),
                                ui.id().with("pip_seek"),
                                egui::Sense::click(),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(seek_r, 2.0, egui::Color32::from_white_alpha(72));
                        let ratio = if minfo.duration > 0.5 {
                            (minfo.current_time / minfo.duration).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        if ratio > 0.002 {
                            let fill = egui::Rect::from_min_max(
                                seek_r.min,
                                egui::pos2(seek_r.min.x + seek_r.width() * ratio, seek_r.max.y),
                            );
                            ui.painter().rect_filled(fill, 2.0, p.accent);
                            ui.painter().circle_filled(
                                egui::pos2(fill.max.x, sc_y),
                                if seek_resp.hovered() { 5.0 } else { 3.5 },
                                egui::Color32::WHITE,
                            );
                        }
                        if seek_resp.clicked() && minfo.duration > 0.5 {
                            if let Some(pos) = seek_resp.interact_pointer_pos() {
                                seek_ratio = Some(
                                    ((pos.x - seek_r.min.x) / seek_r.width().max(1.0)).clamp(0.0, 1.0) as f64,
                                );
                            }
                        }

                        let mute_r = egui::Rect::from_center_size(
                            egui::pos2(rect.max.x - 22.0, sc_y),
                            egui::vec2(26.0, 26.0),
                        );
                        let mute_resp = ui
                            .interact(mute_r, ui.id().with("pip_mute"), egui::Sense::click())
                            .on_hover_text(if minfo.muted { "Unmute" } else { "Mute" })
                            .on_hover_cursor(egui::CursorIcon::PointingHand);
                        ui.painter().circle_filled(
                            mute_r.center(),
                            13.0,
                            if mute_resp.hovered() {
                                egui::Color32::from_black_alpha(190)
                            } else {
                                egui::Color32::from_black_alpha(132)
                            },
                        );
                        draw_volume_icon(
                            ui.painter(),
                            mute_r.center(),
                            minfo.muted,
                            if minfo.muted {
                                egui::Color32::from_rgb(248, 113, 113)
                            } else {
                                egui::Color32::WHITE
                            },
                        );
                        if mute_resp.clicked() {
                            do_mute = true;
                        }
                    }
                    let _ = ppp;
                });
        });

        if let Some(sz) = new_size {
            self.pip_size = sz;
        }
        if let Some(r) = seek_ratio {
            self.media_seek(pip_id, r);
        }
        if do_play {
            self.media_toggle_play(pip_id);
        }
        if do_prev {
            self.media_prev(pip_id);
        }
        if do_next {
            self.media_next(pip_id);
        }
        if do_mute {
            self.media_toggle_mute(pip_id);
        }
        if back_to_tab {
            self.media_exit_pip(pip_id);
            self.switch_to_tab(pip_id);
        } else if close_pip {
            self.media_exit_pip(pip_id);
        }
    }
}

/// Studio-grade 32-band logarithmic WASAPI loopback + `rustfft` spectrum analyzer
/// with vertical LED gradient, ballistic gravity peak-hold dots, horizon reflection,
/// frequency scale ticks, and smooth Catmull-Rom EQ response overlay.
fn draw_acoustics_visualizer(
    painter: &egui::Painter,
    rect: egui::Rect,
    bands: &[f32; 32],
    peaks: &[f32; 32],
    eq: &[f32; 10],
    boost_pct: u16,
    mode: AudioSpatialMode,
    p: theme::Palette,
) {
    let stage_bg = egui::Color32::from_rgb(0x09, 0x0D, 0x15);
    painter.rect_filled(rect, 12.0, stage_bg);
    painter.rect_stroke(
        rect,
        12.0,
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 24)),
        egui::StrokeKind::Inside,
    );

    let inner = rect.shrink2(egui::vec2(10.0, 12.0));
    let floor_y = inner.max.y - 17.0;
    let main_h = (floor_y - inner.min.y).max(24.0);

    for i in 0..=3 {
        let y = inner.min.y + main_h * (i as f32 / 3.0);
        painter.line_segment(
            [egui::pos2(inner.min.x, y), egui::pos2(inner.max.x, y)],
            egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 13)),
        );
    }

    let count = bands.len() as f32;
    let gap = 2.1_f32;
    let bw = ((inner.width() - gap * (count - 1.0)) / count).max(2.0);
    for i in 0..bands.len() {
        let amp = bands[i].clamp(0.015, 1.0);
        let pk = peaks[i].clamp(amp, 1.0);
        let x = inner.min.x + (i as f32) * (bw + gap);
        let bh = (main_h - 6.0) * amp;
        let top_y = floor_y - bh;

        // Vertical segmented gradient bar (cyan -> emerald -> amber peak)
        let seg_h = 3.2_f32;
        let seg_gap = 1.2_f32;
        let mut sy = floor_y - seg_h;
        while sy + seg_h > top_y {
            let h_frac = ((floor_y - sy) / main_h).clamp(0.0, 1.0);
            let col = if h_frac > 0.78 {
                egui::Color32::from_rgb(0xF5, 0x9E, 0x0B)
            } else if h_frac > 0.48 {
                egui::Color32::from_rgb(0x10, 0xB9, 0x81)
            } else {
                lerp_color(p.accent, egui::Color32::from_rgb(0x38, 0xBD, 0xF8), h_frac * 2.0)
            };
            let clamped_top = sy.max(top_y);
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(x, clamped_top), egui::pos2(x + bw, sy + seg_h)),
                1.0,
                col,
            );
            sy -= seg_h + seg_gap;
        }

        // Subtle mirror reflection beneath floor horizon
        let refl_h = (bh * 0.16).min(7.0);
        painter.rect_filled(
            egui::Rect::from_min_max(egui::pos2(x, floor_y + 1.5), egui::pos2(x + bw, floor_y + 1.5 + refl_h)),
            1.0,
            p.accent.gamma_multiply(0.18),
        );

        // Ballistic peak-hold LED cap
        let pk_y = (floor_y - (main_h - 6.0) * pk - 2.0).max(inner.min.y);
        painter.line_segment(
            [egui::pos2(x, pk_y), egui::pos2(x + bw, pk_y)],
            egui::Stroke::new(1.7_f32, egui::Color32::from_rgba_unmultiplied(248, 250, 252, 225)),
        );
    }

    painter.line_segment(
        [egui::pos2(inner.min.x, floor_y + 0.5), egui::pos2(inner.max.x, floor_y + 0.5)],
        egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
    );

    // Frequency scale labels
    let labels = ["32", "64", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];
    for (i, lbl) in labels.iter().enumerate() {
        let t = i as f32 / (labels.len() - 1) as f32;
        painter.text(
            egui::pos2(inner.min.x + t * inner.width(), inner.max.y - 1.0),
            egui::Align2::CENTER_BOTTOM,
            *lbl,
            egui::FontId::proportional(8.8),
            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 195),
        );
    }

    // Smooth Catmull-Rom EQ curve overlay
    let ctrl: Vec<egui::Pos2> = eq
        .iter()
        .enumerate()
        .map(|(i, &db)| {
            let t = i as f32 / 9.0;
            let norm = ((db + 12.0) / 24.0).clamp(0.0, 1.0);
            egui::pos2(
                inner.min.x + t * inner.width(),
                floor_y - norm * (main_h - 10.0) - 5.0,
            )
        })
        .collect();
    let mut curve_pts = Vec::with_capacity(64);
    for i in 0..ctrl.len() - 1 {
        let p0 = ctrl[i.saturating_sub(1)];
        let p1 = ctrl[i];
        let p2 = ctrl[i + 1];
        let p3 = ctrl[(i + 2).min(ctrl.len() - 1)];
        for step in 0..6 {
            let t = step as f32 / 6.0;
            let t2 = t * t;
            let t3 = t2 * t;
            let cx = 0.5 * ((2.0 * p1.x) + (-p0.x + p2.x) * t + (2.0 * p0.x - 5.0 * p1.x + 4.0 * p2.x - p3.x) * t2 + (-p0.x + 3.0 * p1.x - 3.0 * p2.x + p3.x) * t3);
            let cy = 0.5 * ((2.0 * p1.y) + (-p0.y + p2.y) * t + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2 + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3);
            curve_pts.push(egui::pos2(cx, cy.clamp(inner.min.y, floor_y)));
        }
    }
    if let Some(&last) = ctrl.last() {
        curve_pts.push(last);
    }
    painter.add(egui::Shape::line(
        curve_pts,
        egui::Stroke::new(1.7_f32, egui::Color32::from_rgba_unmultiplied(147, 197, 253, 210)),
    ));

    let db = 20.0 * ((boost_pct as f32 / 100.0).max(0.01)).log10();
    painter.text(
        egui::pos2(rect.min.x + 10.0, rect.min.y + 7.0),
        egui::Align2::LEFT_TOP,
        format!("{} · +{:.1} dB", mode.short_label(), db),
        egui::FontId::proportional(9.8),
        egui::Color32::from_rgba_unmultiplied(226, 232, 240, 220),
    );
}

fn encode_bytes_base64(input: &[u8]) -> String {
    const TBL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TBL[((n >> 18) & 63) as usize] as char);
        out.push(TBL[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TBL[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn build_ext_icon_data_uris(extensions: &[vane_core::LoadedExtension]) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for ext in extensions {
        let Some(path) = ext.icon_path() else {
            continue;
        };
        let ext_lower = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let uri = if ext_lower == "svg" {
            std::fs::read(&path)
                .ok()
                .filter(|b| !b.is_empty() && b.len() <= 512 * 1024)
                .map(|b| format!("data:image/svg+xml;base64,{}", encode_bytes_base64(&b)))
        } else {
            encode_image_as_data_uri(&path)
        };
        if let Some(u) = uri {
            map.insert(ext.id.clone(), u);
        }
    }
    map
}

fn decode_ext_icon_texture(
    ctx: &egui::Context,
    ext_id: &str,
    path: &std::path::Path,
) -> Option<egui::TextureHandle> {
    let (w, h, rgba) = decode_icon_png_rgba(path)?;
    let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    Some(ctx.load_texture(format!("ext_icon_{ext_id}"), color, egui::TextureOptions::LINEAR))
}

fn main() -> eframe::Result<()> {
    let _ = prepare_cef_dll_directory();
    init_windows_app_identity();
    notify_windows_icon_cache_refresh();
    if let Ok(exe) = std::env::current_exe() {
        let _ = register_windows_pdf_context_menu(&exe);
    }
    let startup_args: Vec<String> = std::env::args().skip(1).collect();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Vane")
            .with_icon(Arc::new(theme::build_vane_icon()))
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(true)
            .with_inner_size([1120.0, 700.0])
            .with_min_inner_size([780.0, 500.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Vane",
        options,
        Box::new(move |cc| {
            let mut app = VaneApp::new(cc);
            for arg in &startup_args {
                let p = std::path::PathBuf::from(arg);
                if p.exists()
                    && p.extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
                {
                    let tid = app.open_new_tab("vane://pdf", true);
                    app.pending_open_pdf = Some((tid, p, Instant::now()));
                } else if arg.starts_with("http://") || arg.starts_with("https://") {
                    app.open_new_tab(arg, true);
                }
            }
            Ok(Box::new(app))
        }),
    )
}
