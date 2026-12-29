#[derive(Debug, Clone)]
pub struct ExtensionCardData {
    pub id: String,
    pub cws_id: String,
    pub name: String,
    pub version: String,
    pub mv_label: String,
    pub description: String,
    pub enabled: bool,
    pub pinned: bool,
    pub patterns: String,
    pub permissions: String,
    pub icon_data_uri: String,
    pub folder_path: String,
    pub has_service_worker: bool,
    pub has_dashboard: bool,
    pub risk_level: String,
    pub risk_summary: String,
}

#[derive(Debug, Clone, Default)]
pub struct InternalPageData {
    pub dark_mode: bool,
    pub accent_name: String,
    pub frame_bg_hex: String,
    pub canvas_hex: String,
    pub surface_hex: String,
    pub border_hex: String,
    pub ink_hex: String,
    pub muted_hex: String,
    pub accent_hex: String,
    pub accent_soft_hex: String,
    pub webview2_version: String,
    pub search_engine_id: String,
    pub dns_provider_id: String,
    pub dns_provider_label: String,
    pub send_dnt: bool,
    pub block_third_party_cookies: bool,
    pub enable_drm: bool,
    pub show_media_pill: bool,
    pub ublock_active: bool,
    pub private_tab_count: usize,
    pub is_private: bool,
    pub proxy_active: bool,
    pub startup_mode_id: String,
    pub show_newtab_pins: bool,
    pub show_newtab_recent: bool,
    pub download_dir: String,
    pub shield_enabled: bool,
    pub blocked_total: u64,
    pub custom_blocked_hosts: Vec<String>,
    pub zoom_pct: i32,
    pub idle_suspend_secs: u64,
    pub tab_count: usize,
    pub suspended_count: usize,
    pub bookmarks: Vec<(String, String)>,
    pub extensions: Vec<ExtensionCardData>,
    pub ext_developer_mode: bool,
    pub ext_pin_new_to_toolbar: bool,
    /// `(title, url, timestamp_secs)`
    pub history: Vec<(String, String, u64)>,
    /// `(id, filename, url, path, status_label, timestamp_secs, size_bytes)`
    pub downloads: Vec<(u64, String, String, String, String, u64, u64)>,
    pub download_progress: std::collections::HashMap<u64, (u64, u64)>,
    pub main_pid: u32,
    pub main_ram_mb: f32,
    pub child_process_count: usize,
    pub child_ram_mb: f32,
    pub engine_backend_id: String,
    pub engine_status_summary: String,
    pub cef_available: bool,
    pub cef_runtime_dir: String,
    pub news_feed_mode_id: String,
    /// `(title, url, source, category, published, image_url)`
    pub news_items: Vec<(String, String, String, String, String, String)>,
    pub newtab_wallpaper_css: String,
    pub newtab_wallpaper_id: String,
    pub adblock_auto_update: bool,
    pub adblock_can_install: bool,
    pub custom_accent_hex: String,
    pub ask_download_location: bool,
    pub auto_pip_on_switch: bool,
    pub audio_boost_pct: u16,
    pub audio_spatial_mode_id: String,
    pub quick_search_show_history: bool,
    pub quick_search_site_default: bool,
    pub adblock_update_status: String,
    pub adblock_update_url: String,
    pub adblock_update_available: bool,
    pub news_region: String,
    pub news_category: String,
    /// `(id, title, photo_url)` real scenic wallpapers for Start Page Customize
    pub wallpaper_photos: Vec<(String, String, String)>,
    pub wallpaper_auto_switch: String,
    pub auto_recover_tabs: bool,
    pub custom_sidebar_hex: String,
    pub custom_tab_hex: String,
    pub custom_handle_hex: String,
    pub enable_privacy_report: bool,
    pub enable_vane_ai: bool,
    pub enable_vane_acoustics: bool,
    pub enable_tab_previews: bool,
    pub enable_universal_search: bool,
    pub enable_smart_memory: bool,
    pub pdf_studio_enabled: bool,
    pub ext_progress_state: String,
    pub ext_progress_pct: u32,
    pub ext_progress_msg: String,
    pub top_blocked_domains: Vec<(String, u64)>,
    pub notes_json: String,
    pub newtab_card_style: String,
    pub nt_search_opacity: u8,
    pub nt_search_blur: u8,
    pub nt_card_opacity: u8,
    pub nt_card_blur: u8,
    pub nt_news_opacity: u8,
    pub nt_news_blur: u8,
    pub vengine_render_mode: String,
    pub native_tab_count: usize,
    pub veil_search_engine_id: String,
    pub veil_custom_search_url: String,
    pub veil_region_id: String,
    pub veil_proxy_url: String,
    pub shield_default_mode: u8,
    pub shield_ads_blocked: u64,
    pub shield_trackers_blocked: u64,
    pub shield_popups_blocked: u64,
    pub shield_custom_blocked: u64,
    pub shield_custom_rules: Vec<String>,
    /// `(host, mode_override_opt, [ads, trackers, popups, custom])`
    pub shield_site_rows: Vec<(String, Option<u8>, [u32; 4])>,
    /// `(host, selectors)`
    pub shield_cosmetic_rows: Vec<(String, Vec<String>)>,
    /// `(host, url, category_label, rule)`
    pub shield_recent_blocks: Vec<(String, String, String, String)>,
    pub cef_extensions_restart_needed: bool,
    pub button_material_id: String,
    pub liquid_glass_clear_lens: bool,
    pub captures: Vec<vane_core::CaptureEntry>,
}

impl InternalPageData {
    pub fn minimal(dark_mode: bool) -> Self {
        Self {
            dark_mode,
            ..Self::default()
        }
    }
}

fn html_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Approved V. squircle logo — crisp white rim, soft ice-blue mist fill, ink V, cobalt dot.
fn vane_logo_svg(size: u32) -> String {
    format!(
        r##"<svg width="{size}" height="{size}" viewBox="0 0 256 256" fill="none" xmlns="http://www.w3.org/2000/svg" aria-label="Vane logo">
  <defs>
    <linearGradient id="vaneBg_{size}" x1="24" y1="24" x2="232" y2="232" gradientUnits="userSpaceOnUse">
      <stop offset="0" stop-color="#FAFBFD"/>
      <stop offset="1" stop-color="#EBF3FD"/>
    </linearGradient>
  </defs>
  <rect x="10" y="10" width="236" height="236" rx="64" fill="#FFFFFF" stroke="#DEE6F2" stroke-width="4"/>
  <rect x="22" y="22" width="212" height="212" rx="54" fill="url(#vaneBg_{size})"/>
  <path d="M70 91L111 173L152 91" stroke="#111827" stroke-width="28" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="178" cy="164" r="17.5" fill="#0A84FF"/>
</svg>"##
    )
}

fn site_emblem_svg(title: &str, url: &str) -> String {
    let lu = url.to_ascii_lowercase();
    if lu.contains("google.") {
        return r##"<svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <path d="M20.2 12.2c0-.6-.1-1.2-.2-1.7H12v3.3h4.6c-.2 1.1-.8 2-1.7 2.6v2.1h2.8c1.6-1.5 2.5-3.7 2.5-6.3z" fill="#4285F4"/>
  <path d="M12 20.5c2.3 0 4.2-.8 5.6-2l-2.8-2.1c-.8.5-1.7.8-2.8.8-2.2 0-4-1.5-4.7-3.4H4.5v2.2c1.4 2.7 4.2 4.5 7.5 4.5z" fill="#34A853"/>
  <path d="M7.3 13.8c-.2-.5-.3-1.2-.3-1.8s.1-1.3.3-1.8V8H4.5C3.9 9.2 3.5 10.6 3.5 12s.4 2.8 1 4l2.8-2.2z" fill="#FBBC05"/>
  <path d="M12 6.8c1.3 0 2.4.4 3.3 1.3l2.4-2.4C16.2 4.3 14.3 3.5 12 3.5 8.7 3.5 5.9 5.3 4.5 8l2.8 2.2C8 8.3 9.8 6.8 12 6.8z" fill="#EA4335"/>
</svg>"##.to_string();
    }
    if lu.contains("github.") {
        return r#"<svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="12" cy="12.5" r="8.5" fill="var(--ink)"/>
  <circle cx="7.5" cy="7.2" r="2.2" fill="var(--ink)"/>
  <circle cx="16.5" cy="7.2" r="2.2" fill="var(--ink)"/>
  <circle cx="12" cy="13.2" r="4.4" fill="var(--surface)"/>
  <circle cx="10.2" cy="12.8" r="1" fill="var(--ink)"/>
  <circle cx="13.8" cy="12.8" r="1" fill="var(--ink)"/>
</svg>"#.to_string();
    }
    if lu.contains("youtube.") {
        return r##"<svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <rect x="2" y="5.5" width="20" height="13" rx="4" fill="#E62B2B"/>
  <polygon points="10,9 16,12 10,15" fill="#FFFFFF"/>
</svg>"##.to_string();
    }
    if lu.contains("rust-lang.") {
        return r##"<svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="12" cy="12" r="7.4" stroke="#C9512E" stroke-width="2.1"/>
  <text x="12" y="15.5" text-anchor="middle" font-size="10.5" font-weight="700" fill="#C9512E">R</text>
</svg>"##.to_string();
    }
    if lu.contains("vane://extensions") {
        return r#"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <rect x="4" y="4" width="6.5" height="6.5" rx="1.8" stroke="var(--accent)" stroke-width="2"/>
  <rect x="13.5" y="4" width="6.5" height="6.5" rx="1.8" stroke="var(--accent)" stroke-width="2"/>
  <rect x="4" y="13.5" width="6.5" height="6.5" rx="1.8" stroke="var(--accent)" stroke-width="2"/>
  <rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.8" stroke="var(--accent)" stroke-width="2"/>
</svg>"#.to_string();
    }
    if lu.contains("vane://settings") {
        return r#"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="12" cy="12" r="4.5" stroke="var(--accent)" stroke-width="2"/>
  <path d="M12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1" stroke="var(--accent)" stroke-width="2" stroke-linecap="round"/>
</svg>"#.to_string();
    }
    if lu.contains("vane://history") {
        return r#"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="12" cy="12" r="8" stroke="var(--accent)" stroke-width="2"/>
  <path d="M12 7.5V12l3.2 2" stroke="var(--accent)" stroke-width="2" stroke-linecap="round"/>
</svg>"#.to_string();
    }
    if lu.contains("vane://downloads") {
        return r#"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <path d="M12 4v10m0 0l-4-4m4 4l4-4M5 18h14" stroke="var(--accent)" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
</svg>"#.to_string();
    }
    if lu.contains("example.com") {
        return r##"<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
  <circle cx="12" cy="12" r="8" stroke="#1D8A62" stroke-width="2"/>
  <ellipse cx="12" cy="12" rx="3.8" ry="8" stroke="#1D8A62" stroke-width="1.8"/>
  <line x1="4" y1="12" x2="20" y2="12" stroke="#1D8A62" stroke-width="1.8"/>
</svg>"##.to_string();
    }
    let ch = title
        .chars()
        .find(|c| c.is_alphanumeric())
        .unwrap_or('V')
        .to_ascii_uppercase()
        .to_string();
    format!(r#"<span class="emblem-mono">{}</span>"#, html_escape(&ch))
}

fn host_label(url: &str) -> String {
    let stripped = url
        .trim()
        .strip_prefix("https://")
        .or_else(|| url.trim().strip_prefix("http://"))
        .unwrap_or(url.trim());
    let host = stripped.split('/').next().unwrap_or(stripped);
    host.strip_prefix("www.").unwrap_or(host).to_string()
}

fn page_shell(title: &str, data: &InternalPageData, body_html: &str) -> String {
    let escaped_title = html_escape(title);
    let accent_on = {
        let hex = data.accent_hex.trim().trim_start_matches('#');
        let bright = if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
            let lin = |s: f32| if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) };
            (0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)) > 0.36
        } else {
            data.dark_mode
        };
        if bright { "#101216" } else { "#FFFFFF" }
    };
    let shield_green = if data.dark_mode { "#3DCF91" } else { "#158052" };
    let warn_col = if data.dark_mode { "#F5B342" } else { "#B46905" };
    let err_col = if data.dark_mode { "#F46A72" } else { "#C82836" };
    let search_alpha = (data.nt_search_opacity.clamp(50, 100) as f32) / 100.0;
    let dropdown_alpha = (data.nt_search_opacity.clamp(90, 100) as f32) / 100.0;
    let card_alpha = (data.nt_card_opacity.clamp(35, 100) as f32) / 100.0;
    let news_alpha = (data.nt_news_opacity.clamp(35, 100) as f32) / 100.0;
    let base_rgb = if data.dark_mode { "28, 31, 36" } else { "255, 255, 255" };
    let search_bg_css = format!("rgba({base_rgb}, {search_alpha:.2})");
    let dropdown_bg_css = format!("rgba({base_rgb}, {dropdown_alpha:.2})");
    let card_bg_css = format!("rgba({base_rgb}, {card_alpha:.2})");
    let news_bg_css = format!("rgba({base_rgb}, {news_alpha:.2})");
    let search_blur_css = format!("blur({}px) saturate(180%)", data.nt_search_blur.min(40));
    let card_blur_css = format!("blur({}px) saturate(170%)", data.nt_card_blur.min(40));
    let news_blur_css = format!("blur({}px) saturate(165%)", data.nt_news_blur.min(40));
    let vars = format!(
        "--frame:{};--canvas:{};--surface:{};--border:{};--ink:{};--muted:{};--accent:{};--accent-soft:{};--accent-on:{};--green:{};--warn:{};--err:{};--nt-search-bg:{};--nt-dropdown-bg:{};--nt-search-blur:{};--nt-card-bg:{};--nt-card-blur:{};--nt-news-bg:{};--nt-news-blur:{};",
        data.frame_bg_hex,
        data.canvas_hex,
        data.surface_hex,
        data.border_hex,
        data.ink_hex,
        data.muted_hex,
        data.accent_hex,
        data.accent_soft_hex,
        accent_on,
        shield_green,
        warn_col,
        err_col,
        search_bg_css,
        dropdown_bg_css,
        search_blur_css,
        card_bg_css,
        card_blur_css,
        news_bg_css,
        news_blur_css,
    );
    let theme_attr = if data.dark_mode { "dark" } else { "light" };
    let mat_attr = match data.button_material_id.as_str() {
        "windows_mica" => "windows_mica",
        "windows_fluent" => "windows_fluent",
        "opaque_matte" => "opaque_matte",
        "material_you" => "material_you",
        _ => "liquid_glass",
    };
    let lens_attr = if data.liquid_glass_clear_lens { "clear" } else { "crystal" };
    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme_attr}" data-material="{mat_attr}" data-glass-lens="{lens_attr}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escaped_title}</title>
<style>
:root {{ {vars} }}
* {{ box-sizing: border-box; }}
::selection {{ background: var(--accent-soft); color: var(--ink); }}
::-webkit-scrollbar {{ width: 6px; height: 6px; }}
::-webkit-scrollbar-track {{ background: transparent; }}
::-webkit-scrollbar-thumb {{ background: var(--border); border-radius: 999px; }}
::-webkit-scrollbar-thumb:hover {{ background: var(--muted); }}
::-webkit-scrollbar-thumb:active {{ background: var(--accent); }}
html, body {{
  margin: 0;
  padding: 0;
  min-height: 100vh;
  background: var(--canvas);
  color: var(--ink);
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Display", "SF Pro Text", "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
  font-size: 14px;
  line-height: 1.47;
  -webkit-font-smoothing: antialiased;
  font-variant-numeric: tabular-nums;
}}
:focus-visible {{
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}}
.newtab-wrap {{
  --nt-bg: #F5F5F7;
  --nt-tile: #FFFFFF;
  --nt-line: rgba(0, 0, 0, 0.08);
  --nt-divider: rgba(0, 0, 0, 0.06);
  --nt-ink: #1D1D1F;
  --nt-muted: #6E6E73;
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 68px 28px 28px;
  position: relative;
  background: var(--nt-bg);
  color: var(--nt-ink);
}}
html[data-theme="dark"] .newtab-wrap {{
  --nt-bg: #1D1D1F;
  --nt-tile: #272729;
  --nt-line: rgba(255, 255, 255, 0.10);
  --nt-divider: rgba(255, 255, 255, 0.07);
  --nt-ink: #F5F5F7;
  --nt-muted: #98989D;
}}
.newtab-wrap.is-private {{
  --nt-bg: #14151E;
  --nt-tile: #1E202B;
  --nt-line: rgba(255, 255, 255, 0.10);
  --nt-divider: rgba(255, 255, 255, 0.07);
  --nt-ink: #F5F5F7;
  --nt-muted: #A4ADC0;
  --accent: #A594F9;
  --accent-soft: rgba(165, 148, 249, 0.18);
  --accent-on: #141225;
  color: var(--nt-ink);
}}
.newtab-wrap.card-glass {{
  --nt-tile: rgba(255, 255, 255, 0.72);
  --nt-line: rgba(255, 255, 255, 0.58);
  --nt-blur: blur(26px) saturate(185%);
  --nt-shadow: 0 10px 28px rgba(15, 23, 42, 0.08), inset 0 1px 0 rgba(255, 255, 255, 0.62);
}}
html[data-theme="dark"] .newtab-wrap.card-glass {{
  --nt-tile: rgba(28, 28, 34, 0.64);
  --nt-line: rgba(255, 255, 255, 0.16);
  --nt-shadow: 0 12px 32px rgba(0, 0, 0, 0.34), inset 0 1px 0 rgba(255, 255, 255, 0.14);
}}
.newtab-wrap.card-translucent {{
  --nt-tile: rgba(255, 255, 255, 0.42);
  --nt-line: rgba(255, 255, 255, 0.36);
  --nt-blur: blur(18px) saturate(150%);
  --nt-shadow: 0 6px 18px rgba(15, 23, 42, 0.05), inset 0 1px 0 rgba(255, 255, 255, 0.40);
}}
html[data-theme="dark"] .newtab-wrap.card-translucent {{
  --nt-tile: rgba(22, 24, 30, 0.38);
  --nt-line: rgba(255, 255, 255, 0.12);
  --nt-shadow: 0 8px 22px rgba(0, 0, 0, 0.25), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.newtab-wrap.card-opaque {{
  --nt-blur: none;
  --nt-shadow: 0 4px 12px rgba(15, 23, 42, 0.04);
}}
.newtab-wrap.is-private {{
  --nt-bg: #0B0E17;
  --nt-tile: #141826;
  --nt-line: rgba(165, 148, 249, 0.18);
  --nt-divider: rgba(255, 255, 255, 0.08);
  --nt-ink: #F8FAFC;
  --nt-muted: #94A3B8;
  --accent: #A594F9;
  --accent-soft: rgba(165, 148, 249, 0.20);
  --accent-on: #0F0B24;
  background: radial-gradient(circle at 50% 0%, rgba(109, 93, 246, 0.18) 0%, rgba(11, 14, 23, 0) 54%), #0B0E17;
  color: var(--nt-ink);
}}
.newtab-wrap.is-private.card-glass,
.newtab-wrap.is-private.card-translucent,
.newtab-wrap.is-private.card-opaque {{
  --nt-tile: rgba(22, 26, 40, 0.82);
  --nt-line: rgba(255, 255, 255, 0.12);
  --nt-blur: blur(26px) saturate(160%);
  --nt-shadow: 0 14px 36px rgba(0, 0, 0, 0.45), inset 0 1px 0 rgba(255, 255, 255, 0.08);
}}
.newtab-wrap.is-private .glass-pill {{
  background: rgba(34, 38, 58, 0.90);
  color: #F8FAFC;
  border-color: rgba(255, 255, 255, 0.14);
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.28);
}}
.newtab-wrap.is-private .glass-pill:hover {{
  background: rgba(52, 58, 86, 0.96);
  border-color: rgba(165, 148, 249, 0.48);
}}
.newtab-wrap.is-private .search-form {{
  background: rgba(20, 24, 38, 0.92);
  border-color: rgba(165, 148, 249, 0.30);
  box-shadow: 0 10px 30px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 255, 255, 0.06);
}}
.newtab-wrap.is-private .priv-stat {{
  background: transparent;
  border-color: rgba(255, 255, 255, 0.11);
}}
.newtab-wrap.is-private .fav-squircle {{
  background: rgba(22, 26, 40, 0.88);
  border-color: rgba(255, 255, 255, 0.11);
}}
.newtab-wrap.is-private .seg-btn {{
  background: rgba(255, 255, 255, 0.06);
  color: #CBD5E1;
  border-color: rgba(255, 255, 255, 0.12);
  box-shadow: none;
}}
.newtab-wrap.is-private .seg-btn:hover {{
  color: #FFFFFF;
  border-color: rgba(165, 148, 249, 0.6);
}}
.newtab-wrap.is-private .seg-btn.active {{
  background: #A594F9;
  color: #0F0B24;
  border-color: #A594F9;
  font-weight: 600;
}}
.newtab-wrap.is-private .text-input {{
  background: rgba(11, 14, 23, 0.88);
  color: #F8FAFC;
  border-color: rgba(255, 255, 255, 0.14);
}}
.newtab-wrap.is-private .priv-domain-row {{
  background: rgba(255, 255, 255, 0.04);
  border-color: rgba(255, 255, 255, 0.08);
}}
.veil-badge {{
  display: inline-flex;
  align-items: center;
  gap: 7px;
  padding: 4px 12px;
  border-radius: 999px;
  font-size: 11.2px;
  font-weight: 600;
  letter-spacing: 0.015em;
  background: rgba(165, 148, 249, 0.14);
  color: #DDD6FE;
  border: 1px solid rgba(165, 148, 249, 0.34);
  margin-bottom: 14px;
}}
.veil-dot {{
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: #34D399;
  box-shadow: 0 0 8px #34D399;
}}
.veil-grid {{
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
  width: 100%;
}}
@media (max-width: 720px) {{
  .veil-grid {{ grid-template-columns: 1fr; }}
}}
.veil-card {{
  background: rgba(22, 26, 40, 0.82);
  border: 1px solid rgba(255, 255, 255, 0.11);
  border-radius: 16px;
  padding: 16px 18px;
  -webkit-backdrop-filter: blur(26px) saturate(160%);
  backdrop-filter: blur(26px) saturate(160%);
  box-shadow: 0 12px 30px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 255, 255, 0.07);
}}
.veil-card-title {{
  font-size: 13.5px;
  font-weight: 600;
  color: #F8FAFC;
  margin: 0 0 3px;
}}
.veil-card-sub {{
  font-size: 11.6px;
  color: #94A3B8;
  margin: 0 0 11px;
}}
.veil-pill-row {{
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}}
.shield-kpi-grid {{
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 10px;
  margin-bottom: 18px;
}}
@media (max-width: 820px) {{
  .shield-kpi-grid {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }}
}}
.shield-kpi {{
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px 15px;
}}
.shield-kpi-val {{
  font-size: 22px;
  font-weight: 700;
  color: var(--ink);
  line-height: 1.15;
  letter-spacing: -0.02em;
}}
.shield-kpi-lbl {{
  font-size: 11.5px;
  color: var(--muted);
  margin-top: 4px;
}}
.shield-table {{
  width: 100%;
  border-collapse: collapse;
  font-size: 12.5px;
}}
.shield-table th, .shield-table td {{
  text-align: left;
  padding: 9px 10px;
  border-bottom: 1px solid var(--border);
  vertical-align: middle;
}}
.shield-table th {{
  font-size: 11px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--muted);
}}
.shield-sel {{
  background: var(--canvas);
  color: var(--ink);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 4px 8px;
  font-size: 12px;
  cursor: pointer;
}}
.ext-restart-banner {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 11px 14px;
  margin-bottom: 14px;
  border-radius: 12px;
  background: rgba(245, 179, 66, 0.14);
  border: 1px solid rgba(245, 179, 66, 0.42);
  color: var(--ink);
  font-size: 12.5px;
}}
.newtab-wrap.has-wp .mg-brief-card,
.newtab-wrap.card-glass .mg-brief-card,
.newtab-wrap.card-translucent .mg-brief-card {{
  background: var(--nt-news-bg, rgba(255, 255, 255, 0.82));
  -webkit-backdrop-filter: blur(24px) saturate(185%);
  backdrop-filter: blur(24px) saturate(185%);
  border-color: rgba(255, 255, 255, 0.68);
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.05), 0 4px 10px -2px rgba(0, 0, 0, 0.10), 0 18px 34px -10px rgba(0, 0, 0, 0.16), inset 0 1px 0 rgba(255, 255, 255, 0.82);
}}
html[data-theme="dark"] .newtab-wrap.has-wp .mg-brief-card,
html[data-theme="dark"] .newtab-wrap.card-glass .mg-brief-card,
html[data-theme="dark"] .newtab-wrap.card-translucent .mg-brief-card {{
  background: rgba(24, 28, 38, 0.80);
  border-color: rgba(255, 255, 255, 0.14);
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.24), 0 18px 34px -10px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.newtab-wrap.card-glass .recent-list,
.newtab-wrap.card-translucent .recent-list,
.newtab-wrap.card-glass .privacy-card,
.newtab-wrap.card-translucent .privacy-card,
.newtab-wrap.card-glass .fav-squircle,
.newtab-wrap.card-translucent .fav-squircle {{
  background: var(--nt-card-bg, var(--nt-tile));
  -webkit-backdrop-filter: var(--nt-card-blur, var(--nt-blur, none));
  backdrop-filter: var(--nt-card-blur, var(--nt-blur, none));
  box-shadow: var(--nt-shadow, none);
}}
.newtab-inner {{
  width: 100%;
  max-width: 820px;
  display: flex;
  flex-direction: column;
  align-items: center;
  position: relative;
  z-index: 2;
  animation: ntEnter 320ms cubic-bezier(0.22, 1, 0.36, 1) both;
}}
.newtab-wide {{
  width: 100%;
  max-width: min(1240px, 94vw);
  margin: 0 auto;
  position: relative;
  z-index: 2;
  animation: ntEnter 380ms cubic-bezier(0.22, 1, 0.36, 1) both;
}}
@keyframes ntEnter {{
  from {{ opacity: 0; transform: translateY(10px); }}
  to {{ opacity: 1; transform: translateY(0); }}
}}
@media (prefers-reduced-motion: reduce) {{
  .newtab-inner, .newtab-wide, .news-region-wrap.open .news-region-menu {{ animation: none !important; }}
  .mg-cover img, .mg-spot img, .mg-slide img, .mg-brief-thumb img {{ transform: none !important; }}
  .mg-prog-fill, #vane-media-insights-host.mi-loading .news-ctrl-btn svg {{ animation: none !important; }}
  .mi-body {{ transition: none !important; }}
  * {{ transition-duration: 0.01ms !important; }}
}}
.nt-glance {{
  width: 100%;
  max-width: 760px;
  margin: 18px auto 20px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  text-align: center;
}}
.nt-glance-date {{
  font-size: 28px;
  font-weight: 600;
  letter-spacing: -0.025em;
  line-height: 1.15;
  color: var(--nt-ink);
  margin: 0;
}}
.nt-glance-sub {{
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-wrap: wrap;
  gap: 8px;
  font-size: 13px;
  font-weight: 500;
  color: var(--nt-muted);
  line-height: 1.3;
}}
.nt-glance-chip {{
  display: inline-flex;
  align-items: center;
  gap: 5px;
  height: 26px;
  padding: 0 11px;
  border-radius: 999px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  color: var(--nt-ink);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: transform 120ms cubic-bezier(0.2, 0, 0, 1), border-color 120ms ease;
}}
.nt-glance-chip:hover {{
  border-color: var(--accent);
  transform: translateY(-1px);
}}
.nt-search-wrap {{
  width: 100%;
  max-width: 760px;
  margin: 0 auto;
  position: relative;
  z-index: 20;
}}
.nt-dropdown {{
  position: absolute;
  top: calc(100% + 8px);
  left: 0;
  right: 0;
  background: var(--nt-dropdown-bg, var(--nt-tile));
  -webkit-backdrop-filter: var(--nt-search-blur, blur(24px));
  backdrop-filter: var(--nt-search-blur, blur(24px));
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  box-shadow: 0 18px 42px rgba(10, 14, 24, 0.22);
  padding: 6px;
  display: none;
  flex-direction: column;
  gap: 2px;
  z-index: 40;
}}
.nt-dropdown.open {{
  display: flex;
  animation: ntEnter 140ms cubic-bezier(0.22, 1, 0.36, 1) both;
}}
.nt-sug-cmd {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  border-radius: 12px;
  background: var(--accent-soft);
  border: 1px solid var(--accent);
  cursor: pointer;
  margin-bottom: 4px;
}}
.nt-sug-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  border: 0;
  background: transparent;
  color: var(--nt-ink);
  border-radius: 8px;
  padding: 8px 12px;
  font-size: 13px;
  cursor: pointer;
  text-align: left;
  transition: background 100ms ease;
}}
.nt-sug-row:hover, .nt-sug-row.sel {{
  background: var(--surface);
}}
.nt-sug-sub {{
  font-size: 11px;
  color: var(--nt-muted);
  white-space: nowrap;
}}
.brand-stack {{
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 24px;
}}
.wordmark {{
  font-size: 34px;
  font-weight: 600;
  letter-spacing: -0.025em;
  line-height: 1.1;
  margin: 0;
  color: var(--nt-ink);
}}
.private-hero-caption {{
  font-size: 14px;
  font-weight: 400;
  color: var(--nt-muted);
  max-width: 480px;
  text-align: center;
  margin: -10px 0 24px;
  line-height: 1.47;
  letter-spacing: -0.01em;
}}
/* Clean solid Vane pill search input */
.search-form {{
  width: 100%;
  max-width: 760px;
  height: 52px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  gap: 10px;
  background: var(--nt-search-bg, var(--nt-tile));
  -webkit-backdrop-filter: var(--nt-search-blur, blur(24px));
  backdrop-filter: var(--nt-search-blur, blur(24px));
  border: 1px solid var(--nt-line);
  border-radius: 9999px;
  padding: 6px 8px 6px 20px;
  box-shadow: 0 10px 28px rgba(10, 14, 24, 0.10);
  transition: border-color 140ms ease, box-shadow 140ms ease;
}}
.search-form:focus-within {{
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}}
.search-glass-icon {{
  color: var(--nt-muted);
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}}
.search-input {{
  flex: 1;
  background: transparent;
  color: var(--nt-ink);
  caret-color: var(--accent);
  border: none;
  font-size: 16px;
  font-weight: 400;
  letter-spacing: -0.015em;
  padding: 6px 0;
  outline: none;
}}
.search-input::placeholder {{
  color: var(--nt-muted);
}}
.vane-go {{
  width: 36px;
  height: 36px;
  border-radius: 9999px;
  background: var(--accent);
  color: var(--accent-on);
  border: 1px solid rgba(255,255,255,0.22);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.28), 0 4px 12px var(--accent-soft);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 120ms cubic-bezier(0.2, 0, 0, 1), filter 110ms ease, box-shadow 120ms ease;
}}
.vane-go:hover {{
  filter: brightness(1.07);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.34), 0 6px 16px var(--accent-soft);
}}
.vane-go:active {{
  transform: scale(0.95);
}}
.vane-section {{
  width: 100%;
  margin-top: 32px;
  text-align: left;
}}
.vane-section-title {{
  font-size: 15px;
  font-weight: 600;
  letter-spacing: -0.018em;
  color: var(--nt-ink);
  margin: 0 0 12px;
  padding: 0 2px;
}}
/* Crisp solid Vane utility tiles (no blur, no shadow spam) */
.fav-grid {{
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
  gap: 16px 14px;
}}
.fav-item {{
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  background: none;
  border: none;
  padding: 0;
  cursor: pointer;
  color: var(--nt-ink);
  transition: transform 130ms cubic-bezier(0.2, 0, 0, 1);
}}
.fav-item:hover {{
  transform: translateY(-2px);
}}
.fav-item:active {{
  transform: scale(0.95);
}}
.fav-squircle {{
  width: 62px;
  height: 62px;
  border-radius: 16px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  transition: border-color 120ms ease;
}}
.fav-item:hover .fav-squircle {{
  border-color: var(--accent);
}}
.fav-img {{
  width: 30px;
  height: 30px;
  border-radius: 8px;
  object-fit: contain;
}}
.fav-label {{
  font-size: 12px;
  font-weight: 400;
  letter-spacing: -0.01em;
  color: var(--nt-ink);
  max-width: 82px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: center;
}}
/* Solid hairline-bordered utility row */
.privacy-card {{
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 16px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  padding: 18px 20px;
}}
.priv-top {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
}}
.priv-stats {{
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0;
  border-top: 1px solid var(--nt-line);
  border-bottom: 1px solid var(--nt-line);
  padding: 14px 0;
}}
.priv-stat {{
  background: transparent;
  border: none;
  border-left: 1px solid var(--nt-line);
  border-radius: 0;
  padding: 2px 16px;
}}
.priv-stat:first-child {{
  padding-left: 0;
  border-left: none;
}}
@media (max-width: 720px) {{
  .priv-stats {{
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 12px 0;
    padding: 12px 0;
  }}
  .priv-stat:nth-child(odd) {{
    padding-left: 0;
    border-left: none;
  }}
}}
.priv-stat-num {{
  font-size: 16px;
  font-weight: 700;
  color: var(--nt-ink);
  font-variant-numeric: tabular-nums;
  line-height: 1.2;
}}
.priv-stat-lbl {{
  font-size: 11px;
  color: var(--nt-muted);
  margin-top: 2px;
}}
.priv-details summary {{
  cursor: pointer;
  font-size: 12px;
  font-weight: 600;
  color: var(--accent);
  list-style: none;
  display: inline-flex;
  align-items: center;
  gap: 6px;
}}
.priv-details summary::-webkit-details-marker {{ display: none; }}
.priv-domains {{
  margin-top: 10px;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  gap: 8px;
}}
.priv-domain-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 7px 10px;
  border-radius: 8px;
  background: rgba(118, 118, 128, 0.06);
  border: 1px solid var(--nt-line);
  font-size: 11.8px;
}}
.news-pager {{
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 10px;
  margin-top: 20px;
  flex-wrap: wrap;
}}
.news-pager-seg {{
  display: inline-flex;
  align-items: center;
  gap: 2px;
  padding: 4px;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.84);
  -webkit-backdrop-filter: blur(22px) saturate(180%);
  backdrop-filter: blur(22px) saturate(180%);
  border: 1px solid rgba(255, 255, 255, 0.72);
  box-shadow: 0 4px 18px rgba(15, 23, 42, 0.14), inset 0 1px 0 rgba(255, 255, 255, 0.85);
}}
html[data-theme="dark"] .news-pager-seg {{
  background: rgba(28, 30, 38, 0.82);
  border-color: rgba(255, 255, 255, 0.16);
  box-shadow: 0 6px 22px rgba(0, 0, 0, 0.36), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.news-pg-btn {{
  min-width: 30px;
  height: 28px;
  padding: 0 10px;
  border-radius: 999px;
  border: none;
  background: transparent;
  color: #1C1C1E;
  font-size: 12.2px;
  font-weight: 500;
  cursor: pointer;
  transition: background 150ms cubic-bezier(0.2, 0, 0, 1), color 150ms ease, transform 120ms ease;
}}
html[data-theme="dark"] .news-pg-btn {{
  color: #F5F5F7;
}}
.news-pg-btn:hover {{
  background: rgba(118, 118, 128, 0.14);
}}
.news-pg-btn:active {{
  transform: scale(0.94);
}}
.news-pg-btn.active {{
  background: #1C1C1E;
  color: #FFFFFF;
  font-weight: 600;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.18);
}}
html[data-theme="dark"] .news-pg-btn.active {{
  background: #F5F5F7;
  color: #111318;
}}
.news-more-btn {{
  height: 36px;
  padding: 0 18px;
  border-radius: 999px;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: 1px solid rgba(255, 255, 255, 0.72);
  background: rgba(255, 255, 255, 0.86);
  -webkit-backdrop-filter: blur(22px) saturate(180%);
  backdrop-filter: blur(22px) saturate(180%);
  color: #1C1C1E;
  font-size: 12.4px;
  font-weight: 500;
  letter-spacing: -0.01em;
  cursor: pointer;
  box-shadow: 0 4px 18px rgba(15, 23, 42, 0.14), inset 0 1px 0 rgba(255, 255, 255, 0.85);
  transition: transform 140ms cubic-bezier(0.2, 0, 0, 1), background 140ms ease, box-shadow 140ms ease;
}}
html[data-theme="dark"] .news-more-btn {{
  background: rgba(28, 30, 38, 0.84);
  border-color: rgba(255, 255, 255, 0.16);
  color: #F5F5F7;
  box-shadow: 0 6px 22px rgba(0, 0, 0, 0.36), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.news-more-btn:hover {{
  background: rgba(255, 255, 255, 0.96);
  transform: translateY(-1px);
  box-shadow: 0 6px 22px rgba(15, 23, 42, 0.18);
}}
html[data-theme="dark"] .news-more-btn:hover {{
  background: rgba(42, 45, 56, 0.94);
}}
.news-more-btn:active {{
  transform: scale(0.96);
}}
.mg-band.pg-hidden {{
  display: none !important;
}}
#vane-media-insights-host {{
  width: 100%;
}}
.mi-body {{
  transition: opacity 240ms cubic-bezier(0.22, 1, 0.36, 1), transform 240ms cubic-bezier(0.22, 1, 0.36, 1);
}}
#vane-media-insights-host.mi-loading .mi-body {{
  opacity: 0.40;
  transform: translateY(2px);
  pointer-events: none;
}}
@keyframes vaneSpin {{
  from {{ transform: rotate(0deg); }}
  to {{ transform: rotate(360deg); }}
}}
#vane-media-insights-host.mi-loading .news-ctrl-btn svg {{
  animation: vaneSpin 720ms linear infinite;
}}
.privacy-left {{
  display: flex;
  align-items: center;
  gap: 14px;
  min-width: 0;
}}
.privacy-icon {{
  width: 36px;
  height: 36px;
  border-radius: 8px;
  background: var(--accent-soft);
  color: var(--accent);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}}
.privacy-title {{
  font-size: 14px;
  font-weight: 600;
  letter-spacing: -0.014em;
  color: var(--nt-ink);
  margin: 0;
}}
.privacy-sub {{
  font-size: 12.5px;
  font-weight: 400;
  color: var(--nt-muted);
  margin: 2px 0 0;
}}
.privacy-meta {{
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
}}
.glass-pill {{
  height: 32px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.84);
  -webkit-backdrop-filter: blur(20px) saturate(180%);
  backdrop-filter: blur(20px) saturate(180%);
  color: #1C1C1E;
  border: 1px solid rgba(15, 23, 42, 0.12);
  border-radius: 9999px;
  padding: 0 13px;
  font-size: 12.2px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  box-shadow: 0 2px 10px rgba(15, 23, 42, 0.08);
  transition: transform 140ms cubic-bezier(0.2, 0, 0, 1), background 140ms ease;
}}
html[data-theme="dark"] .glass-pill {{
  background: rgba(34, 36, 46, 0.84);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.16);
}}
.glass-pill:hover {{
  background: rgba(255, 255, 255, 0.96);
  transform: translateY(-1px);
}}
html[data-theme="dark"] .glass-pill:hover {{
  background: rgba(48, 52, 64, 0.94);
}}
.glass-pill:active {{
  transform: scale(0.96);
}}
/* Grouped/inset list for Recently Visited */
.recent-list {{
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  overflow: hidden;
}}
.recent-row {{
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  background: transparent;
  border: none;
  border-bottom: 1px solid var(--nt-divider);
  padding: 11px 16px;
  cursor: pointer;
  text-align: left;
  color: var(--nt-ink);
  transition: background 110ms ease;
}}
.recent-row:last-child {{
  border-bottom: none;
}}
.recent-row:hover {{
  background: var(--accent-soft);
}}
.recent-card-icon {{
  width: 26px;
  height: 26px;
  border-radius: 8px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  overflow: hidden;
}}
.recent-card-icon img {{
  width: 18px;
  height: 18px;
  object-fit: contain;
}}
.recent-card-meta {{
  min-width: 0;
  flex: 1;
}}
.recent-card-title {{
  display: block;
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.012em;
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}
.recent-card-host {{
  font-size: 12px;
  font-weight: 400;
  color: var(--nt-muted);
  white-space: nowrap;
}}
.btn-primary {{
  background: var(--accent);
  color: var(--accent-on);
  border: 1px solid rgba(255,255,255,0.20);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.28), 0 4px 12px var(--accent-soft);
  border-radius: 9999px;
  padding: 9px 20px;
  font-size: 13.5px;
  font-weight: 600;
  cursor: pointer;
  transition: filter 110ms ease-out, box-shadow 120ms ease, transform 120ms cubic-bezier(0.2, 0, 0, 1);
}}
.btn-primary:hover {{
  filter: brightness(1.07);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.34), 0 6px 16px var(--accent-soft);
}}
.btn-primary:active {{
  transform: scale(0.95);
}}
.emblem-mono {{
  font-size: 17px;
  font-weight: 600;
  color: var(--accent);
}}
.recent-host {{
  color: var(--muted);
  font-size: 12px;
  white-space: nowrap;
}}
.quiet-footer {{
  margin-top: auto;
  padding-top: 40px;
  padding-bottom: 52px;
  display: flex;
  gap: 20px;
  flex-wrap: wrap;
  justify-content: center;
}}
.quiet-link {{
  background: none;
  border: none;
  color: var(--nt-muted);
  font-size: 12px;
  font-weight: 400;
  letter-spacing: -0.01em;
  cursor: pointer;
  padding: 4px 2px;
  transition: color 110ms ease;
}}
.quiet-link:hover {{
  color: var(--nt-ink);
}}
.page-wrap {{
  max-width: 760px;
  margin: 0 auto;
  padding: 36px 28px 64px;
}}
body.vane-page {{
  background: #F5F5F7;
  color: #1D1D1F;
}}
html[data-theme="dark"] body.vane-page {{
  background: #14171F;
  color: #F5F5F7;
}}
.sf-card {{
  background: rgba(255, 255, 255, 0.92);
  border: 1px solid rgba(15, 23, 42, 0.08);
  border-radius: 16px;
  overflow: hidden;
  box-shadow: 0 1px 0 rgba(255, 255, 255, 0.85) inset, 0 8px 24px -16px rgba(15, 23, 42, 0.14);
  transition: border-color 140ms ease, box-shadow 160ms ease;
}}
html[data-theme="dark"] .sf-card {{
  background: rgba(30, 35, 46, 0.86);
  border-color: rgba(255, 255, 255, 0.10);
  box-shadow: 0 1px 0 rgba(255, 255, 255, 0.07) inset;
}}
.sf-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 16px 20px;
  border-bottom: 1px solid rgba(15, 23, 42, 0.06);
  transition: background 140ms ease;
}}
.sf-row:hover {{
  background: rgba(15, 23, 42, 0.025);
}}
html[data-theme="dark"] .sf-row {{
  border-bottom-color: rgba(255, 255, 255, 0.07);
}}
html[data-theme="dark"] .sf-row:hover {{
  background: rgba(255, 255, 255, 0.035);
}}
.sf-row:last-child {{
  border-bottom: none;
}}
@media (prefers-reduced-motion: reduce) {{
  .sf-card, .sf-row, .btn-ghost, .swatch {{
    transition: none !important;
  }}
}}
.mg-bands {{
  display: flex;
  flex-direction: column;
  gap: 18px;
}}
.mg-band {{
  display: grid;
  gap: 16px;
  align-items: stretch;
}}
.mg-band.mosaic-left {{
  grid-template-columns: minmax(0, 7fr) minmax(0, 5fr);
}}
.mg-band.mosaic-right {{
  grid-template-columns: minmax(0, 5fr) minmax(0, 7fr);
}}
.mg-band.mosaic-center {{
  grid-template-columns: repeat(3, minmax(0, 1fr));
}}
.mg-band.mosaic-tail {{
  grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
}}
@media (max-width: 1020px) {{
  .mg-band.mosaic-left,
  .mg-band.mosaic-right,
  .mg-band.mosaic-center {{
    grid-template-columns: 1fr;
  }}
}}
.mg-cover {{
  position: relative;
  border-radius: 18px;
  overflow: hidden;
  min-height: 320px;
  height: 100%;
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: linear-gradient(145deg, #1E2433 0%, #10141D 100%);
  padding: 0;
  text-align: left;
  cursor: pointer;
  color: #FFFFFF;
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.08), 0 6px 14px -4px rgba(0, 0, 0, 0.14), 0 22px 38px -12px rgba(0, 0, 0, 0.24);
  transition: transform 260ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 260ms ease, border-color 220ms ease;
}}
.mg-cover:hover,
.mg-spot:hover {{
  transform: translateY(-3px);
  border-color: rgba(255, 255, 255, 0.32);
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.18), 0 14px 24px -6px rgba(0, 0, 0, 0.22), 0 28px 46px -12px rgba(0, 0, 0, 0.30);
}}
.mg-cover:focus-visible,
.mg-spot:focus-visible,
.mg-carousel:focus-visible,
.mg-brief-row:focus-visible {{
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}}
.mg-cover img,
.mg-spot img {{
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 560ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-cover:hover img,
.mg-spot:hover img {{
  transform: scale(1.065);
}}
.mg-scrim {{
  position: relative;
  z-index: 2;
  width: 100%;
  height: 100%;
  min-height: 320px;
  padding: 18px 20px 20px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: linear-gradient(180deg, rgba(8, 11, 18, 0.22) 0%, rgba(8, 11, 18, 0.06) 36%, rgba(8, 11, 18, 0.78) 74%, rgba(8, 11, 18, 0.96) 100%);
}}
.mg-spot {{
  position: relative;
  border-radius: 18px;
  overflow: hidden;
  min-height: 152px;
  height: 100%;
  border: 1px solid rgba(255, 255, 255, 0.16);
  background: linear-gradient(145deg, #1E2433 0%, #10141D 100%);
  padding: 0;
  text-align: left;
  cursor: pointer;
  color: #FFFFFF;
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.08), 0 4px 10px -2px rgba(0, 0, 0, 0.12), 0 16px 28px -10px rgba(0, 0, 0, 0.22);
  transition: transform 260ms cubic-bezier(0.22, 1, 0.36, 1), box-shadow 260ms ease, border-color 220ms ease;
}}
.mg-spot-scrim {{
  position: relative;
  z-index: 2;
  width: 100%;
  height: 100%;
  min-height: 152px;
  padding: 14px 16px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  background: linear-gradient(180deg, rgba(8, 11, 18, 0.24) 0%, rgba(8, 11, 18, 0.10) 38%, rgba(8, 11, 18, 0.88) 100%);
}}
.mg-spot-stack {{
  display: grid;
  grid-template-rows: repeat(2, minmax(0, 1fr));
  gap: 16px;
  min-height: 320px;
}}
.mg-top-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}}
.mg-badge {{
  display: inline-block;
  font-size: 11px;
  font-weight: 600;
  color: #FFFFFF;
  background: rgba(255, 255, 255, 0.18);
  -webkit-backdrop-filter: blur(12px);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.28);
  border-radius: 999px;
  padding: 4px 10px;
  letter-spacing: 0.01em;
}}
.mg-ext {{
  width: 28px;
  height: 28px;
  border-radius: 999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: #FFFFFF;
  background: rgba(12, 16, 24, 0.48);
  -webkit-backdrop-filter: blur(12px);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.24);
  flex-shrink: 0;
  transition: background 180ms ease;
}}
.mg-ext svg {{
  width: 13px;
  height: 13px;
  transition: transform 220ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-cover:hover .mg-ext,
.mg-spot:hover .mg-ext {{
  background: rgba(12, 16, 24, 0.72);
}}
.mg-cover:hover .mg-ext svg,
.mg-spot:hover .mg-ext svg {{
  transform: translate(2px, -2px);
}}
.mg-bottom {{
  display: flex;
  flex-direction: column;
  gap: 7px;
}}
.mg-title {{
  color: #FFFFFF;
  font-size: 19px;
  font-weight: 700;
  line-height: 1.25;
  letter-spacing: -0.022em;
  margin: 0;
  text-shadow: 0 2px 8px rgba(0, 0, 0, 0.50);
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}}
.mg-spot-title {{
  color: #FFFFFF;
  font-size: 14.5px;
  font-weight: 700;
  line-height: 1.3;
  letter-spacing: -0.016em;
  margin: 0;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.48);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}}
.mg-foot {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}}
.mg-meta {{
  font-size: 12px;
  color: rgba(255, 255, 255, 0.84);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.mg-read-pill {{
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11px;
  font-weight: 600;
  color: #FFFFFF;
  background: rgba(255, 255, 255, 0.18);
  -webkit-backdrop-filter: blur(12px);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.28);
  border-radius: 999px;
  padding: 4px 10px;
  white-space: nowrap;
  opacity: 0;
  transform: translateY(6px);
  transition: opacity 220ms ease, transform 260ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-read-pill svg {{
  width: 12px;
  height: 12px;
}}
.mg-cover:hover .mg-read-pill,
.mg-cover:focus-visible .mg-read-pill {{
  opacity: 1;
  transform: translateY(0);
}}
.mg-brief-card {{
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 18px;
  padding: 16px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  min-width: 0;
  color: var(--nt-ink);
  box-shadow: 0 2px 6px -2px rgba(0, 0, 0, 0.08), 0 0 0 1px rgba(25, 28, 33, 0.04);
}}
.mg-brief-head {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding-bottom: 10px;
  margin-bottom: 4px;
  border-bottom: 1px solid rgba(128, 128, 128, 0.22);
}}
.mg-brief-label {{
  font-size: 12px;
  font-weight: 600;
  letter-spacing: -0.01em;
}}
.mg-brief-sub {{
  font-size: 11px;
  color: var(--nt-muted);
}}
.mg-brief-list {{
  display: flex;
  flex-direction: column;
  flex: 1;
  justify-content: space-between;
}}
.mg-brief-row {{
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 9px 4px;
  border: 0;
  border-bottom: 1px solid rgba(128, 128, 128, 0.16);
  background: transparent;
  text-align: left;
  cursor: pointer;
  color: inherit;
  border-radius: 10px;
  transition: background 140ms ease, transform 180ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-brief-row:last-child {{
  border-bottom: 0;
}}
.mg-brief-row:hover {{
  background: rgba(128, 128, 128, 0.10);
  transform: translateX(2px);
}}
.mg-brief-thumb {{
  width: 58px;
  height: 48px;
  border-radius: 10px;
  overflow: hidden;
  flex-shrink: 0;
  background: rgba(15, 23, 42, 0.12);
}}
.mg-brief-thumb img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 380ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-brief-row:hover .mg-brief-thumb img {{
  transform: scale(1.07);
}}
.mg-brief-meta {{
  min-width: 0;
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 3px;
}}
.mg-brief-title {{
  font-size: 12.5px;
  font-weight: 600;
  line-height: 1.34;
  letter-spacing: -0.012em;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}}
.mg-brief-src {{
  font-size: 11px;
  color: var(--nt-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.news-cat {{
  display: inline-block;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
}}
.section-head-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 10px;
  flex-wrap: wrap;
}}
.sf-seg {{
  display: inline-flex;
  align-items: center;
  background: rgba(118, 118, 128, 0.12);
  border-radius: 999px;
  padding: 2px;
  gap: 2px;
}}
.sf-seg button {{
  background: transparent;
  color: var(--nt-muted, var(--muted));
  border: none;
  border-radius: 999px;
  padding: 4px 10px;
  font-size: 11.5px;
  font-weight: 500;
  cursor: pointer;
  transition: background 110ms ease, color 110ms ease;
}}
.sf-seg button.active {{
  background: var(--accent);
  color: var(--accent-on);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.25), 0 2px 6px var(--accent-soft);
  font-weight: 600;
}}
.customize-btn {{
  position: fixed;
  top: 16px;
  right: 18px;
  width: 38px;
  height: 38px;
  z-index: 45;
  background: rgba(255, 255, 255, 0.86);
  -webkit-backdrop-filter: blur(22px) saturate(180%);
  backdrop-filter: blur(22px) saturate(180%);
  color: #1C1C1E;
  border: 1px solid rgba(255, 255, 255, 0.72);
  border-radius: 999px;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  box-shadow: 0 6px 22px rgba(15, 23, 42, 0.14), inset 0 1px 0 rgba(255, 255, 255, 0.85);
  transition: transform 140ms cubic-bezier(0.2, 0, 0, 1), background 140ms ease, box-shadow 140ms ease;
}}
html[data-theme="dark"] .customize-btn {{
  background: rgba(28, 30, 38, 0.84);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.16);
  box-shadow: 0 8px 26px rgba(0, 0, 0, 0.38), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.customize-btn:hover {{
  background: rgba(255, 255, 255, 0.96);
  transform: translateY(-1px);
  box-shadow: 0 8px 26px rgba(15, 23, 42, 0.18);
}}
html[data-theme="dark"] .customize-btn:hover {{
  background: rgba(42, 45, 56, 0.94);
}}
.customize-btn:active {{
  transform: scale(0.96);
}}
.customize-pop {{
  display: none;
  position: fixed;
  top: 62px;
  right: 18px;
  width: 292px;
  max-height: calc(100vh - 84px);
  overflow-y: auto;
  background: rgba(255, 255, 255, 0.92);
  -webkit-backdrop-filter: blur(26px) saturate(180%);
  backdrop-filter: blur(26px) saturate(180%);
  color: #1C1C1E;
  border: 1px solid rgba(15, 23, 42, 0.10);
  border-radius: 16px;
  padding: 16px;
  box-shadow: 0 20px 48px rgba(15, 23, 42, 0.18), 0 4px 12px rgba(15, 23, 42, 0.08);
  z-index: 60;
}}
html[data-theme="dark"] .customize-pop {{
  background: rgba(24, 27, 35, 0.92);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.14);
  box-shadow: 0 22px 52px rgba(0, 0, 0, 0.48);
}}
.customize-pop.open {{
  display: block;
}}
.customize-pop .sf-seg {{
  width: 100%;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
}}
.customize-pop .sf-seg button {{
  width: 100%;
  text-align: center;
  padding: 5px 8px;
}}
.cust-head {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding-bottom: 10px;
  margin-bottom: 6px;
  border-bottom: 1px solid var(--nt-line);
}}
.cust-title {{
  font-size: 13.5px;
  font-weight: 600;
  letter-spacing: -0.015em;
}}
.cust-close {{
  width: 26px;
  height: 26px;
  padding: 0;
  border: none;
  border-radius: 999px;
  background: transparent;
  color: var(--nt-muted);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background 110ms ease, color 110ms ease;
}}
.cust-close:hover {{
  background: rgba(118, 118, 128, 0.14);
  color: var(--nt-ink);
}}
.cust-group {{
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 10px 0;
  border-top: 1px solid var(--nt-line);
}}
.cust-group-lbl {{
  font-size: 12px;
  font-weight: 500;
  color: var(--nt-ink);
}}
.cust-sub-lbl {{
  font-size: 11px;
  color: var(--nt-muted);
  margin-top: 2px;
}}
.news-hero {{
  width: 100%;
  height: 146px;
  object-fit: cover;
  border-radius: 10px;
  margin-bottom: 10px;
  background: var(--nt-bg);
  display: block;
}}
.news-thumb {{
  width: 68px;
  height: 46px;
  object-fit: cover;
  border-radius: 8px;
  flex-shrink: 0;
  background: var(--nt-bg);
  display: block;
}}
.wp-grid {{
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 8px;
  width: 100%;
}}
.wp-chip {{
  height: 32px;
  border-radius: 8px;
  border: 2px solid transparent;
  cursor: pointer;
  font-size: 11px;
  font-weight: 600;
  color: #FFFFFF;
  text-shadow: 0 1px 2px rgba(0, 0, 0, 0.35);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 0 4px;
}}
.wp-chip.light-txt {{
  color: #1D1D1F;
  text-shadow: none;
}}
.wp-chip.active {{
  border-color: var(--accent);
}}
.wp-none-btn {{
  height: 46px;
  border-radius: 10px;
  border: 2px solid var(--nt-line);
  background: var(--surface);
  color: var(--nt-ink);
  font-size: 12px;
  font-weight: 500;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: border-color 120ms ease;
}}
.wp-none-btn.active {{
  border-color: var(--accent);
}}
.wp-photo-btn {{
  position: relative;
  height: 46px;
  border-radius: 10px;
  border: 2px solid var(--border);
  overflow: hidden;
  padding: 0;
  cursor: pointer;
  background: var(--surface-alt);
  transition: border-color 120ms ease;
}}
.wp-photo-btn.active {{
  border-color: var(--accent);
}}
.wp-photo-btn img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}}
.news-head-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  position: relative;
  z-index: 20;
}}
.news-head-left {{
  display: inline-flex;
  align-items: baseline;
  gap: 10px;
  min-width: 0;
}}
.news-heading {{
  font-size: 18px;
  font-weight: 600;
  letter-spacing: -0.02em;
  margin: 0;
}}
.news-sub-meta {{
  font-size: 12px;
  font-weight: 500;
  color: var(--nt-muted);
  white-space: nowrap;
}}
.news-head-controls {{
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}}
.news-ctrl-btn {{
  width: 34px;
  height: 34px;
  padding: 0;
  border-radius: 999px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--nt-line);
  background: var(--nt-tile);
  color: var(--nt-ink);
  cursor: pointer;
  transition: border-color 120ms ease, color 120ms ease, transform 120ms ease;
}}
.news-ctrl-btn svg {{ width: 14px; height: 14px; flex-shrink: 0; }}
.news-ctrl-btn:hover {{
  border-color: var(--accent);
  color: var(--accent);
  transform: translateY(-1px);
}}
.news-head-controls .sf-seg {{
  height: 34px;
  padding: 3px;
  border-radius: 999px;
  border: 1px solid var(--nt-line);
}}
.news-head-controls .sf-seg button {{
  width: 30px;
  height: 28px;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}}
.news-head-controls .sf-seg button svg {{
  width: 14px;
  height: 14px;
  flex-shrink: 0;
}}
.news-cat-strip {{
  display: flex;
  align-items: center;
  gap: 8px;
  overflow-x: auto;
  scrollbar-width: none;
  margin: 12px 0 16px;
  padding-bottom: 2px;
}}
.news-cat-strip::-webkit-scrollbar {{ display: none; }}
.news-cat-strip .seg-btn {{
  height: 34px;
  padding: 0 13px;
  border-radius: 999px;
  font-size: 12.5px;
  font-weight: 500;
  flex-shrink: 0;
  white-space: nowrap;
}}
.news-cat-strip .seg-btn svg {{ width: 14px; height: 14px; flex-shrink: 0; }}
.mg-top {{
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
  margin-bottom: 18px;
  align-items: stretch;
}}
@media (max-width: 860px) {{
  .mg-top {{
    grid-template-columns: 1fr;
  }}
}}
.mg-carousel {{
  position: relative;
  border-radius: 18px;
  overflow: hidden;
  background: #10141D;
  min-height: 332px;
  height: 100%;
  border: 1px solid rgba(255, 255, 255, 0.16);
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.08), 0 6px 14px -4px rgba(0, 0, 0, 0.14), 0 22px 38px -12px rgba(0, 0, 0, 0.24);
}}
.mg-slide {{
  position: absolute;
  inset: 0;
  opacity: 0;
  pointer-events: none;
  transition: opacity 460ms cubic-bezier(0.22, 1, 0.36, 1);
  cursor: pointer;
  border: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  text-align: left;
  background: #10141D;
}}
.mg-slide.active {{
  opacity: 1;
  pointer-events: auto;
}}
.mg-slide img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  transition: transform 560ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-carousel:hover .mg-slide.active img {{
  transform: scale(1.065);
}}
.mg-slide-scrim {{
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(8, 11, 18, 0.18) 0%, rgba(8, 11, 18, 0.06) 36%, rgba(8, 11, 18, 0.78) 74%, rgba(8, 11, 18, 0.96) 100%);
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  padding: 20px 22px 36px;
}}
.mg-slide-title {{
  color: #FFFFFF;
  font-size: 20px;
  font-weight: 700;
  line-height: 1.24;
  letter-spacing: -0.024em;
  margin: 8px 0 8px;
  text-shadow: 0 2px 8px rgba(0, 0, 0, 0.50);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}}
.mg-count {{
  position: absolute;
  top: 14px;
  right: 14px;
  z-index: 3;
  font-size: 11px;
  font-weight: 600;
  color: rgba(255, 255, 255, 0.94);
  background: rgba(12, 16, 24, 0.54);
  -webkit-backdrop-filter: blur(12px);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.22);
  border-radius: 999px;
  padding: 3px 9px;
}}
.mg-arrow {{
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  width: 34px;
  height: 34px;
  border-radius: 999px;
  border: 1px solid rgba(255, 255, 255, 0.24);
  background: rgba(12, 16, 24, 0.56);
  -webkit-backdrop-filter: blur(12px);
  backdrop-filter: blur(12px);
  color: #FFFFFF;
  opacity: 0.84;
  cursor: pointer;
  z-index: 3;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: opacity 160ms ease, background 160ms ease, transform 160ms cubic-bezier(0.22, 1, 0.36, 1);
}}
.mg-arrow:hover {{
  opacity: 1;
  background: rgba(12, 16, 24, 0.82);
}}
.mg-arrow:active {{
  transform: translateY(-50%) scale(0.92);
}}
.mg-arrow svg {{
  width: 15px;
  height: 15px;
}}
.mg-arrow.prev {{ left: 12px; }}
.mg-arrow.next {{ right: 12px; }}
.mg-dots {{
  position: absolute;
  left: 0;
  right: 0;
  bottom: 14px;
  display: flex;
  justify-content: center;
  gap: 6px;
  z-index: 3;
}}
.mg-dot {{
  width: 7px;
  height: 7px;
  border-radius: 999px;
  border: 0;
  background: rgba(255, 255, 255, 0.42);
  padding: 0;
  cursor: pointer;
  transition: width 240ms cubic-bezier(0.22, 1, 0.36, 1), background 200ms ease;
}}
.mg-dot.active {{
  width: 24px;
  background: #FFFFFF;
}}
.mg-prog {{
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 3px;
  background: rgba(255, 255, 255, 0.16);
  z-index: 4;
}}
.mg-prog-fill {{
  height: 100%;
  width: 100%;
  background: rgba(255, 255, 255, 0.92);
  transform-origin: left center;
  transform: scaleX(0);
}}
.mg-prog-fill.running {{
  animation: mgProg 7s linear forwards;
}}
.mg-carousel:hover .mg-prog-fill.running {{
  animation-play-state: paused;
}}
@keyframes mgProg {{
  from {{ transform: scaleX(0); }}
  to {{ transform: scaleX(1); }}
}}
.news-region-wrap {{
  position: relative;
  display: inline-flex;
  align-items: center;
}}
.news-region-btn {{
  height: 34px;
  border-radius: 999px;
  border: 1px solid var(--nt-line);
  background: var(--nt-tile);
  color: var(--nt-ink);
  padding: 0 11px 0 14px;
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: 12.5px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition: border-color 120ms ease, box-shadow 120ms ease, transform 120ms ease;
}}
.news-region-btn:hover,
.news-region-wrap.open .news-region-btn {{
  border-color: var(--accent);
}}
.news-region-wrap.open .news-region-btn {{
  box-shadow: 0 0 0 2px var(--accent-soft);
}}
.news-region-chev {{
  width: 13px;
  height: 13px;
  flex-shrink: 0;
  opacity: 0.72;
  transition: transform 140ms cubic-bezier(0.2, 0, 0, 1);
}}
.news-region-wrap.open .news-region-chev {{
  transform: rotate(180deg);
}}
.news-region-menu {{
  display: none;
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  min-width: 184px;
  max-width: calc(100vw - 32px);
  padding: 6px;
  border-radius: 14px;
  background: var(--nt-tile);
  color: var(--nt-ink);
  border: 1px solid var(--nt-line);
  box-shadow: 0 12px 32px rgba(15, 23, 42, 0.16);
  z-index: 60;
  flex-direction: column;
  gap: 2px;
}}
.news-region-wrap.open .news-region-menu {{
  display: flex;
  animation: menuDrop 120ms cubic-bezier(0.2, 0, 0, 1) both;
}}
@keyframes menuDrop {{
  from {{ opacity: 0; transform: translateY(-4px) scale(0.98); }}
  to {{ opacity: 1; transform: translateY(0) scale(1); }}
}}
html[data-theme="dark"] .news-region-menu {{
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.46);
}}
.news-region-opt {{
  width: 100%;
  height: 32px;
  padding: 0 10px;
  border: none;
  border-radius: 9px;
  background: transparent;
  color: inherit;
  font-family: inherit;
  font-size: 12.5px;
  font-weight: 500;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  cursor: pointer;
  text-align: left;
  transition: background 100ms ease, color 100ms ease;
}}
.news-region-opt:hover,
.news-region-opt:focus-visible {{
  background: rgba(128, 128, 128, 0.12);
  outline: none;
}}
.news-region-opt.active {{
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}}
.news-region-opt svg {{
  width: 14px;
  height: 14px;
  flex-shrink: 0;
  color: var(--accent);
}}
.cws-grid {{
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(250px, 1fr));
  gap: 10px;
  margin-top: 12px;
}}
.cws-card {{
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
}}
.newtab-wrap.has-wp {{
  background-size: cover;
  background-position: center;
  background-attachment: fixed;
}}
.newtab-wrap.has-wp::before {{
  content: "";
  position: fixed;
  inset: 0;
  background: linear-gradient(180deg, rgba(10, 14, 22, 0.44) 0%, rgba(10, 14, 22, 0.24) 38%, rgba(10, 14, 22, 0.64) 100%);
  pointer-events: none;
  z-index: 1;
}}
.newtab-wrap.has-wp .vane-section-title,
.newtab-wrap.has-wp .fav-label,
.newtab-wrap.has-wp .wordmark,
.newtab-wrap.has-wp .quiet-link,
.newtab-wrap.has-wp .nt-glance-date,
.newtab-wrap.has-wp .nt-glance-sub,
.newtab-wrap.has-wp .news-sub-meta {{
  color: #FFFFFF !important;
  text-shadow: 0 1px 8px rgba(0, 0, 0, 0.54);
  opacity: 0.96;
}}
.newtab-wrap.has-wp .quiet-footer {{
  position: relative;
  z-index: 2;
}}
.newtab-wrap.has-wp .seg-btn,
.newtab-wrap.has-wp .news-region-btn,
.newtab-wrap.has-wp .news-ctrl-btn,
.newtab-wrap.has-wp .nt-glance-chip,
.newtab-wrap.has-wp .sf-seg,
.newtab-wrap.has-wp .customize-btn {{
  background-color: rgba(255, 255, 255, 0.88);
  -webkit-backdrop-filter: blur(22px) saturate(180%);
  backdrop-filter: blur(22px) saturate(180%);
  color: #1C1C1E;
  border-color: rgba(255, 255, 255, 0.72);
  box-shadow: 0 4px 18px rgba(15, 23, 42, 0.16), inset 0 1px 0 rgba(255, 255, 255, 0.85);
}}
html[data-theme="dark"] .newtab-wrap.has-wp .seg-btn,
html[data-theme="dark"] .newtab-wrap.has-wp .news-region-btn,
html[data-theme="dark"] .newtab-wrap.has-wp .news-ctrl-btn,
html[data-theme="dark"] .newtab-wrap.has-wp .nt-glance-chip,
html[data-theme="dark"] .newtab-wrap.has-wp .sf-seg,
html[data-theme="dark"] .newtab-wrap.has-wp .customize-btn {{
  background-color: rgba(28, 30, 38, 0.84);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.18);
}}
.newtab-wrap.has-wp .news-region-menu {{
  background: rgba(255, 255, 255, 0.92);
  -webkit-backdrop-filter: blur(24px) saturate(180%);
  backdrop-filter: blur(24px) saturate(180%);
  color: #1C1C1E;
  border-color: rgba(255, 255, 255, 0.78);
  box-shadow: 0 14px 36px rgba(15, 23, 42, 0.22), inset 0 1px 0 rgba(255, 255, 255, 0.90);
}}
html[data-theme="dark"] .newtab-wrap.has-wp .news-region-menu {{
  background: rgba(28, 30, 38, 0.92);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.16);
  box-shadow: 0 16px 40px rgba(0, 0, 0, 0.48), inset 0 1px 0 rgba(255, 255, 255, 0.10);
}}
.newtab-wrap.has-wp .seg-btn.active,
.newtab-wrap.has-wp .sf-seg button.active {{
  background: var(--accent) !important;
  color: #FFFFFF !important;
  border-color: var(--accent) !important;
}}
.newtab-wrap.has-wp .sf-seg button {{
  color: inherit;
}}
.cust-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 7px 0;
  font-size: 12.5px;
}}
.page-head {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 22px;
}}
.page-brand {{
  display: flex;
  align-items: center;
  gap: 12px;
}}
.page-title {{
  font-size: 26px;
  font-weight: 600;
  letter-spacing: -0.02em;
  margin: 0;
}}
.page-sub {{
  color: var(--muted);
  font-size: 13px;
  margin: 2px 0 0;
}}
.page-nav {{
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  margin-bottom: 24px;
  border-bottom: 1px solid var(--border);
  padding-bottom: 10px;
}}
.tab-link {{
  background: transparent;
  color: var(--muted);
  border: 1px solid transparent;
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 13px;
  cursor: pointer;
  transition: color 110ms ease, background 110ms ease;
}}
.tab-link:hover {{
  color: var(--ink);
  background: var(--surface);
}}
.tab-link.active {{
  color: var(--accent);
  background: var(--accent-soft);
  font-weight: 600;
}}
.group {{
  margin-bottom: 24px;
}}
.group-title {{
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--muted);
  margin: 0 0 10px 4px;
}}
.row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 13px 16px;
  margin-bottom: 8px;
}}
button.row {{
  width: 100%;
  text-align: left;
  color: var(--ink);
  cursor: pointer;
  transition: border-color 110ms ease, transform 90ms ease-out;
}}
button.row:hover {{
  border-color: var(--accent);
  transform: translateY(-1px);
}}
.row-title {{
  font-size: 13.5px;
  font-weight: 600;
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}
.row-sub {{
  font-size: 12px;
  color: var(--muted);
  margin: 2px 0 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}
.btn-ghost {{
  background: var(--canvas);
  color: var(--ink);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: border-color 140ms ease, background 140ms ease, transform 110ms ease;
}}
.btn-ghost:hover {{
  border-color: var(--accent);
}}
.btn-ghost:active {{
  transform: scale(0.97);
}}
.btn-ghost.active {{
  background: var(--accent);
  color: var(--accent-on);
  border-color: var(--accent);
}}
.swatches {{
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}}
.swatch {{
  display: inline-flex;
  align-items: center;
  gap: 7px;
  background: var(--canvas);
  color: var(--ink);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 12.5px;
  cursor: pointer;
  transition: border-color 110ms ease, transform 90ms ease-out;
}}
.swatch:hover {{
  transform: translateY(-1px);
}}
.swatch.active {{
  border-color: var(--accent);
  box-shadow: 0 0 0 2px var(--accent-soft);
  font-weight: 600;
}}
.dot {{
  width: 12px;
  height: 12px;
  border-radius: 50%;
  display: inline-block;
}}
.inline-form {{
  display: flex;
  gap: 8px;
  margin-top: 8px;
}}
.text-input {{
  flex: 1;
  background: var(--canvas);
  color: var(--ink);
  caret-color: var(--accent);
  border: 1px solid var(--border);
  border-radius: 8px;
  padding: 8px 12px;
  font-size: 13px;
  outline: none;
}}
.text-input:focus {{
  border-color: var(--accent);
}}
.badge {{
  display: inline-block;
  padding: 3px 9px;
  border-radius: 999px;
  font-size: 11.5px;
  font-weight: 600;
  color: var(--muted);
  border: 1px solid var(--border);
  white-space: nowrap;
}}
.badge.on {{
  color: var(--green);
  border-color: var(--green);
}}
.badge.off {{
  color: var(--warn);
  border-color: var(--warn);
}}
.badge.err {{
  color: var(--err);
  border-color: var(--err);
}}
.empty {{
  border: 1px dashed var(--border);
  border-radius: 12px;
  padding: 20px;
  color: var(--muted);
  font-size: 13px;
  text-align: center;
}}
.controls-row {{
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}}
.seg-row {{
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  margin-bottom: 16px;
}}
.seg-btn {{
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: rgba(255, 255, 255, 0.78);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  color: var(--ink);
  border: 1px solid rgba(15, 23, 42, 0.14);
  border-radius: 999px;
  padding: 6px 13px;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  box-shadow: 0 1px 3px rgba(0,0,0,0.06);
  transition: color 110ms ease, background 110ms ease, border-color 110ms ease, transform 110ms ease;
}}
.seg-btn:hover {{
  color: var(--accent);
  border-color: var(--accent);
  transform: translateY(-1px);
}}
.seg-btn.active {{
  background: var(--accent);
  color: var(--accent-on);
  border-color: var(--accent);
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.26), 0 4px 12px var(--accent-soft);
}}
.seg-btn svg {{ width: 13px; height: 13px; flex-shrink: 0; }}
.nt-sug-ic {{
  width: 24px; height: 24px; border-radius: 8px;
  background: rgba(118,118,128,0.12);
  display: inline-flex; align-items: center; justify-content: center; flex-shrink: 0;
}}
.nt-sug-pill {{
  font-size: 11px; font-weight: 600; color: var(--accent);
  background: var(--accent-soft); border: 1px solid var(--accent-soft);
  border-radius: 999px; padding: 2px 9px; white-space: nowrap; flex-shrink: 0;
}}
.nt-sug-badge {{
  font-size: 11px; color: var(--nt-muted, var(--muted));
  background: rgba(118,118,128,0.10);
  border-radius: 6px; padding: 2px 7px; white-space: nowrap; flex-shrink: 0;
}}
.ext-prog-card {{
  display: none; flex-direction: column; gap: 8px;
  background: var(--surface); border: 1px solid var(--border);
  border-radius: 12px; padding: 12px 15px; margin-bottom: 16px;
}}
.ext-prog-card.open {{
  display: flex;
}}
/* Material-style Vane Extensions Manager */
.ext-shell {{
  width: 100%;
  min-height: 100vh;
  background: var(--canvas);
  color: var(--ink);
}}
.ext-topbar {{
  position: sticky;
  top: 0;
  z-index: 25;
  display: grid;
  grid-template-columns: 228px minmax(0, 1fr) auto;
  align-items: center;
  gap: 16px;
  padding: 12px 24px;
  background: var(--canvas);
  border-bottom: 1px solid var(--border);
}}
.ext-brand {{
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 19px;
  font-weight: 600;
  letter-spacing: -0.02em;
}}
.ext-search-wrap {{
  position: relative;
  max-width: 580px;
  width: 100%;
}}
.ext-search-wrap svg {{
  position: absolute;
  left: 14px;
  top: 50%;
  transform: translateY(-50%);
  color: var(--muted);
  pointer-events: none;
}}
.ext-search {{
  width: 100%;
  height: 38px;
  border-radius: 999px;
  border: 1.5px solid transparent;
  background: rgba(118, 118, 128, 0.12);
  color: var(--ink);
  font-size: 13.5px;
  padding: 0 16px 0 40px;
  outline: none;
  transition: background 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
}}
.ext-search:focus {{
  background: var(--surface);
  border-color: var(--accent);
  box-shadow: 0 0 0 3px var(--accent-soft);
}}
.ext-sw-label {{
  display: inline-flex;
  align-items: center;
  gap: 10px;
  font-size: 13px;
  font-weight: 500;
  color: var(--ink);
  cursor: pointer;
  white-space: nowrap;
  user-select: none;
}}
.vane-sw {{
  position: relative;
  width: 38px;
  height: 22px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: rgba(118, 118, 128, 0.28);
  padding: 0;
  cursor: pointer;
  flex-shrink: 0;
  transition: background 150ms ease, border-color 150ms ease;
}}
.vane-sw::after {{
  content: "";
  position: absolute;
  top: 2px;
  left: 2px;
  width: 16px;
  height: 16px;
  border-radius: 999px;
  background: rgb(255, 255, 255);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.24);
  transition: transform 150ms cubic-bezier(0.2, 0.8, 0.2, 1);
}}
.vane-sw.on {{
  background: var(--accent);
  border-color: var(--accent);
}}
.vane-sw.on::after {{
  transform: translateX(16px);
}}
.ext-devbar {{
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  padding: 10px 24px;
  background: var(--canvas);
  border-bottom: 1px solid var(--border);
}}
.ext-pill-btn {{
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 32px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: transparent;
  color: var(--accent);
  font-size: 12.6px;
  font-weight: 500;
  cursor: pointer;
  transition: background 120ms ease, border-color 120ms ease;
}}
.ext-pill-btn:hover {{
  background: var(--accent-soft);
  border-color: var(--accent);
}}
.ext-pill-btn.solid {{
  background: var(--accent);
  color: var(--accent-on);
  border-color: var(--accent);
}}
.ext-pill-btn.danger {{
  color: var(--err);
}}
.ext-pill-btn.danger:hover {{
  background: rgba(220, 38, 38, 0.10);
  border-color: var(--err);
}}
.ext-body {{
  display: grid;
  grid-template-columns: 228px minmax(0, 1fr);
  gap: 24px;
  max-width: 1260px;
  margin: 0 auto;
  padding: 20px 24px 48px;
}}
@media (max-width: 820px) {{
  .ext-topbar {{ grid-template-columns: 1fr auto; }}
  .ext-search-wrap {{ grid-column: 1 / -1; order: 3; max-width: none; }}
  .ext-body {{ grid-template-columns: 1fr; }}
}}
.ext-rail {{
  display: flex;
  flex-direction: column;
  gap: 4px;
}}
.ext-nav-btn {{
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  border: none;
  border-radius: 999px;
  background: transparent;
  color: var(--ink);
  font-size: 13.2px;
  font-weight: 500;
  padding: 9px 14px;
  text-align: left;
  cursor: pointer;
  transition: background 120ms ease, color 120ms ease;
}}
.ext-nav-btn:hover {{
  background: rgba(118, 118, 128, 0.10);
}}
.ext-nav-btn.active {{
  background: var(--accent-soft);
  color: var(--accent);
  font-weight: 600;
}}
.ext-rail-sep {{
  height: 1px;
  background: var(--border);
  margin: 12px 6px;
}}
.ext-store-callout {{
  border-radius: 12px;
  border: 1px solid var(--border);
  background: var(--surface);
  padding: 13px 14px;
  font-size: 12px;
  color: var(--muted);
  line-height: 1.45;
}}
.ext-store-callout button {{
  margin-top: 8px;
  padding: 0;
  border: none;
  background: transparent;
  color: var(--accent);
  font-size: 12.2px;
  font-weight: 600;
  cursor: pointer;
}}
.ext-section-head {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  flex-wrap: wrap;
  margin-bottom: 14px;
}}
.ext-section-title {{
  font-size: 16.5px;
  font-weight: 600;
  letter-spacing: -0.015em;
  margin: 0;
}}
.ext-grid {{
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 14px;
}}
@media (max-width: 900px) {{
  .ext-grid {{ grid-template-columns: 1fr; }}
}}
.ext-card {{
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 12px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 16px 18px 14px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
  transition: border-color 140ms ease, box-shadow 140ms ease;
}}
.ext-card:hover {{
  border-color: rgba(118, 118, 128, 0.45);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.07);
}}
.ext-card.disabled {{
  opacity: 0.78;
}}
.ext-card-top {{
  display: flex;
  align-items: flex-start;
  gap: 14px;
  min-width: 0;
}}
.ext-icon {{
  width: 40px;
  height: 40px;
  border-radius: 8px;
  background: var(--accent-soft);
  color: var(--accent);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 16px;
  font-weight: 700;
  flex-shrink: 0;
  overflow: hidden;
}}
.ext-icon img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}}
.ext-card-info {{
  flex: 1;
  min-width: 0;
}}
.ext-card-head {{
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}}
.ext-card-name {{
  font-size: 14px;
  font-weight: 600;
  color: var(--ink);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  margin: 0;
}}
.ext-card-ver {{
  font-size: 11.2px;
  color: var(--muted);
  background: var(--canvas);
  border: 1px solid var(--border);
  border-radius: 999px;
  padding: 1px 7px;
  white-space: nowrap;
  flex-shrink: 0;
}}
.ext-risk-badge {{
  font-size: 11px;
  font-weight: 600;
  padding: 1px 7px;
  border-radius: 999px;
  white-space: nowrap;
  flex-shrink: 0;
}}
.ext-risk-low {{
  color: #15803d;
  background: rgba(22, 163, 74, 0.13);
}}
.ext-risk-moderate {{
  color: #b45309;
  background: rgba(217, 119, 6, 0.14);
}}
.ext-risk-high {{
  color: #dc2626;
  background: rgba(220, 38, 38, 0.13);
}}
.ext-card-desc {{
  margin: 4px 0 0;
  font-size: 12.2px;
  line-height: 1.42;
  color: var(--muted);
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}}
.ext-dev-meta {{
  margin-top: 8px;
  display: flex;
  flex-direction: column;
  gap: 3px;
  font-size: 11.3px;
  color: var(--muted);
  word-break: break-all;
}}
.ext-meta-links {{
  display: flex;
  align-items: center;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: 2px;
}}
.ext-link-btn {{
  border: none;
  background: transparent;
  padding: 0;
  color: var(--accent);
  font-size: 11.5px;
  font-weight: 500;
  cursor: pointer;
  text-decoration: underline;
}}
.ext-card-foot {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  padding-top: 10px;
  border-top: 1px solid rgba(118, 118, 128, 0.14);
}}
.ext-pin-btn {{
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  border-radius: 999px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--muted);
  cursor: pointer;
  transition: background 120ms ease, color 120ms ease;
}}
.ext-pin-btn:hover {{
  background: rgba(118, 118, 128, 0.14);
  color: var(--ink);
}}
.ext-pin-btn.active {{
  background: var(--accent-soft);
  color: var(--accent);
}}
.ext-drawer {{
  display: none;
  margin-bottom: 16px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  padding: 14px 16px;
}}
.ext-drawer.open {{
  display: block;
}}
.ext-view-pane {{
  display: none;
}}
.ext-view-pane.active {{
  display: block;
}}
.ext-modal-back {{
  display: none;
  position: fixed;
  inset: 0;
  z-index: 90;
  background: rgba(10, 14, 22, 0.46);
  align-items: center;
  justify-content: center;
  padding: 20px;
}}
.ext-modal-back.open {{
  display: flex;
}}
.ext-modal {{
  width: min(560px, 94vw);
  max-height: 86vh;
  overflow-y: auto;
  background: var(--surface);
  color: var(--ink);
  border: 1px solid var(--border);
  border-radius: 16px;
  padding: 20px 22px;
  box-shadow: 0 20px 54px rgba(0, 0, 0, 0.28);
}}
.ext-detail-row {{
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 9px 0;
  border-top: 1px solid rgba(118, 118, 128, 0.14);
}}
.ext-detail-lbl {{
  font-size: 11px;
  font-weight: 600;
  color: var(--muted);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}}
.ext-detail-val {{
  font-size: 12.6px;
  color: var(--ink);
  word-break: break-word;
}}
.ext-prog-head {{
  display: flex; align-items: center; justify-content: space-between; gap: 10px;
  font-size: 12.5px; font-weight: 500;
}}
.ext-prog-track {{
  width: 100%; height: 6px; border-radius: 999px;
  background: rgba(118,118,128,0.22); overflow: hidden;
}}
.ext-prog-fill {{
  height: 100%; width: 14%; border-radius: 999px;
  background: var(--accent); transition: width 220ms cubic-bezier(0.2, 0.8, 0.2, 1), background 180ms ease;
}}
.ext-prog-card[data-state="working"] .ext-prog-fill {{
  background: linear-gradient(90deg, var(--accent), #60A5FA, var(--accent));
  background-size: 200% 100%;
  animation: vaneProgShimmer 1.3s linear infinite;
}}
@keyframes vaneProgShimmer {{ 0% {{ background-position: 0% 0%; }} 100% {{ background-position: 200% 0%; }} }}
.confirm-bar {{
  display: none;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  background: var(--surface);
  border: 1px solid var(--err);
  border-radius: 12px;
  padding: 10px 14px;
  margin-bottom: 14px;
}}
.confirm-bar.open {{
  display: flex;
}}
.date-group {{
  margin-bottom: 20px;
}}
.date-group-head {{
  font-size: 12px;
  font-weight: 600;
  color: var(--muted);
  letter-spacing: -0.005em;
  margin: 0 0 8px 4px;
}}
.group-card {{
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  overflow: hidden;
}}
.h-row {{
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
  transition: background 110ms ease;
}}
.h-row:last-child {{
  border-bottom: none;
}}
.h-row:hover {{
  background: var(--canvas);
}}
.h-icon {{
  width: 28px;
  height: 28px;
  border-radius: 8px;
  background: var(--canvas);
  border: 1px solid var(--border);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  overflow: hidden;
}}
.h-icon img.fav-img {{
  width: 17px;
  height: 17px;
  object-fit: contain;
}}
.h-meta {{
  min-width: 0;
  flex: 1;
}}
.h-title {{
  font-size: 13.2px;
  font-weight: 600;
  color: var(--ink);
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}
.h-sub {{
  font-size: 11.8px;
  color: var(--muted);
  margin: 1px 0 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}}
.h-time {{
  font-size: 11.5px;
  color: var(--muted);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
  flex-shrink: 0;
}}
.h-actions {{
  display: flex;
  align-items: center;
  gap: 4px;
  opacity: 0;
  transition: opacity 110ms ease;
  flex-shrink: 0;
}}
.h-row:hover .h-actions, .h-row:focus-within .h-actions {{
  opacity: 1;
}}
.icon-act {{
  width: 26px;
  height: 26px;
  border-radius: 8px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--muted);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background 100ms ease, color 100ms ease, border-color 100ms ease;
}}
.icon-act:hover {{
  background: var(--surface);
  color: var(--ink);
  border-color: var(--border);
}}
.icon-act.danger:hover {{
  color: var(--err);
  border-color: var(--err);
}}
.dl-row {{
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 14px 16px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  margin-bottom: 10px;
  transition: border-color 140ms ease, background 140ms ease, transform 140ms ease;
}}
.dl-row:hover {{
  border-color: var(--accent);
}}
.dl-date-head {{
  font-size: 12.5px;
  font-weight: 600;
  color: var(--muted);
  margin: 18px 2px 8px;
}}
.dl-deleted {{
  text-decoration: line-through;
  color: var(--muted);
}}
.dl-deleted-pill {{
  font-size: 11px;
  color: var(--muted);
  margin-left: 8px;
}}
.dl-prog-track {{
  width: 100%;
  max-width: 320px;
  height: 4px;
  border-radius: 999px;
  background: var(--border);
  overflow: hidden;
  margin-top: 6px;
}}
.dl-prog-fill {{
  height: 100%;
  border-radius: 999px;
  background: var(--accent);
  transition: width 220ms ease;
}}
.dl-search-pill {{
  max-width: 460px;
  border-radius: 999px !important;
  padding: 9px 16px !important;
}}
.dl-icon {{
  width: 36px;
  height: 36px;
  border-radius: 8px;
  background: var(--canvas);
  border: 1px solid var(--border);
  color: var(--accent);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}}
.dl-meta {{
  min-width: 0;
  flex: 1;
}}
.dl-actions {{
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
}}
.btn-danger {{
  background: var(--err);
  color: #FFFFFF;
  border: 1px solid var(--err);
  border-radius: 8px;
  padding: 6px 12px;
  font-size: 12.5px;
  font-weight: 600;
  cursor: pointer;
}}
/* --- Vane Capture Gallery & Lightbox --- */
.cap-toolbar {{
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 14px;
}}
.cap-search {{
  flex: 1;
  min-width: 200px;
  max-width: 360px;
  height: 34px;
  padding: 0 14px;
  border-radius: 999px;
  border: 1px solid var(--border);
  background: var(--canvas);
  color: var(--ink);
  font-size: 13px;
  outline: none;
}}
.cap-search:focus {{
  border-color: var(--accent);
}}
.cap-filters {{
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
  align-items: center;
}}
.cap-filter.active {{
  background: var(--accent) !important;
  color: var(--accent-on) !important;
  border-color: var(--accent) !important;
}}
.cap-grid {{
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(264px, 1fr));
  gap: 14px;
}}
.cap-card {{
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 14px;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  transition: transform 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
}}
.cap-card:hover {{
  transform: translateY(-2px);
  border-color: var(--accent);
  box-shadow: 0 10px 26px rgba(0, 0, 0, 0.22);
}}
.cap-thumb {{
  position: relative;
  aspect-ratio: 16 / 10;
  width: 100%;
  background: linear-gradient(145deg, rgba(14, 165, 233, 0.20), rgba(15, 23, 42, 0.56));
  overflow: hidden;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
}}
.cap-thumb img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}}
.cap-thumb-doc {{
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  color: #E2E8F0;
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.04em;
}}
.cap-badges {{
  position: absolute;
  top: 8px;
  right: 8px;
  display: flex;
  gap: 4px;
}}
.cap-badge {{
  padding: 2px 8px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 600;
  background: rgba(12, 14, 18, 0.72);
  color: #F8FAFC;
  -webkit-backdrop-filter: blur(8px);
  backdrop-filter: blur(8px);
  border: 1px solid rgba(255, 255, 255, 0.14);
  letter-spacing: 0.02em;
}}
.cap-body {{
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
}}
.cap-title {{
  font-size: 13px;
  font-weight: 600;
  color: var(--ink);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.cap-meta {{
  font-size: 11.5px;
  color: var(--muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}}
.cap-actions {{
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: auto;
  padding-top: 6px;
}}
.cap-actions .btn-primary,
.cap-actions .btn-ghost {{
  padding: 5px 11px;
  font-size: 12px;
  line-height: 1.2;
}}
.cap-empty {{
  padding: 44px 24px;
  text-align: center;
  color: var(--muted);
  border: 1px dashed var(--border);
  border-radius: 14px;
  background: var(--canvas);
}}
.cap-empty strong {{
  display: block;
  color: var(--ink);
  font-size: 14px;
  margin-bottom: 6px;
}}
.cap-lightbox {{
  display: none;
  position: fixed;
  inset: 0;
  z-index: 90;
  background: rgba(8, 10, 14, 0.86);
  -webkit-backdrop-filter: blur(18px);
  backdrop-filter: blur(18px);
  align-items: center;
  justify-content: center;
  flex-direction: column;
  gap: 12px;
  padding: 28px;
}}
.cap-lightbox.open {{
  display: flex;
}}
.cap-lightbox img {{
  max-width: min(92vw, 1280px);
  max-height: 78vh;
  border-radius: 12px;
  border: 1px solid rgba(255, 255, 255, 0.16);
  box-shadow: 0 24px 64px rgba(0, 0, 0, 0.56);
  background: #0E1013;
}}
.cap-lb-bar {{
  display: flex;
  align-items: center;
  gap: 10px;
  color: #F4F6FA;
  font-size: 13px;
}}

/* --- Unified Button & Control Material Overrides (cascade-final) --- */
/* Circular icon controls ALWAYS stay circular regardless of material */
.vane-go,
.customize-btn,
.news-ctrl-btn {{
  border-radius: 999px !important;
}}

/* Liquid Glass: Frosted Crystal (Light), Smoked Crystal (Dark), and Clear Lens (Experimental) */
html[data-material="liquid_glass"] .btn-primary,
html[data-material="liquid_glass"] .btn-ghost,
html[data-material="liquid_glass"] .chip,
html[data-material="liquid_glass"] .seg-btn,
html[data-material="liquid_glass"] .news-ctrl-btn,
html[data-material="liquid_glass"] .news-region-btn,
html[data-material="liquid_glass"] .nt-glance-chip,
html[data-material="liquid_glass"] .customize-btn,
html[data-material="liquid_glass"] .vane-go {{
  position: relative;
  overflow: hidden;
  border-radius: 999px !important;
  -webkit-backdrop-filter: blur(22px) saturate(190%) brightness(1.04) !important;
  backdrop-filter: blur(22px) saturate(190%) brightness(1.04) !important;
  background-image:
    radial-gradient(120% 85% at var(--mx, 30%) var(--my, 0%), rgba(255, 255, 255, 0.24), transparent 68%) !important;
}}
html[data-theme="light"][data-material="liquid_glass"] .btn-ghost,
html[data-theme="light"][data-material="liquid_glass"] .chip,
html[data-theme="light"][data-material="liquid_glass"] .seg-btn,
html[data-theme="light"][data-material="liquid_glass"] .news-ctrl-btn,
html[data-theme="light"][data-material="liquid_glass"] .news-region-btn,
html[data-theme="light"][data-material="liquid_glass"] .nt-glance-chip,
html[data-theme="light"][data-material="liquid_glass"] .customize-btn {{
  background-color: rgba(255, 255, 255, 0.66) !important;
  color: #0F172A !important;
  border: 1px solid rgba(255, 255, 255, 0.76) !important;
  box-shadow: 0 0 0 1px rgba(15, 23, 42, 0.06), 0 2px 6px -1px rgba(0, 0, 0, 0.08), inset 0 1px 0 rgba(255, 255, 255, 0.90) !important;
}}
html[data-theme="dark"][data-material="liquid_glass"] .btn-ghost,
html[data-theme="dark"][data-material="liquid_glass"] .chip,
html[data-theme="dark"][data-material="liquid_glass"] .seg-btn,
html[data-theme="dark"][data-material="liquid_glass"] .news-ctrl-btn,
html[data-theme="dark"][data-material="liquid_glass"] .news-region-btn,
html[data-theme="dark"][data-material="liquid_glass"] .nt-glance-chip,
html[data-theme="dark"][data-material="liquid_glass"] .customize-btn {{
  background-color: rgba(255, 255, 255, 0.10) !important;
  color: #F8FAFC !important;
  border: 1px solid rgba(255, 255, 255, 0.18) !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.24) !important;
}}
html[data-material="liquid_glass"] .btn-primary,
html[data-material="liquid_glass"] .vane-go {{
  background-color: #0A84FF !important;
  color: #FFFFFF !important;
  border: 1px solid rgba(255, 255, 255, 0.34) !important;
  box-shadow: 0 2px 10px -2px rgba(10, 132, 255, 0.50), inset 0 1px 0 rgba(255, 255, 255, 0.42) !important;
}}
html[data-material="liquid_glass"] .group,
html[data-material="liquid_glass"] .privacy-card,
html[data-material="liquid_glass"] .cap-card {{
  position: relative;
  overflow: hidden;
}}
html[data-theme="light"][data-material="liquid_glass"] .group,
html[data-theme="light"][data-material="liquid_glass"] .privacy-card,
html[data-theme="light"][data-material="liquid_glass"] .cap-card,
html[data-theme="light"][data-material="liquid_glass"] .mg-brief-card,
html[data-theme="light"][data-material="liquid_glass"] .recent-list,
html[data-theme="light"][data-material="liquid_glass"] .fav-squircle {{
  background-color: rgba(255, 255, 255, 0.80) !important;
  color: #0F172A !important;
  border: 1px solid rgba(255, 255, 255, 0.76) !important;
  -webkit-backdrop-filter: blur(26px) saturate(190%) brightness(1.04) !important;
  backdrop-filter: blur(26px) saturate(190%) brightness(1.04) !important;
  box-shadow: 0 0 0 1px rgba(15, 23, 42, 0.06), 0 4px 12px -2px rgba(0, 0, 0, 0.10), 0 18px 36px -10px rgba(0, 0, 0, 0.16), inset 0 1px 0 rgba(255, 255, 255, 0.90) !important;
}}
/* Crisp contrast on white / no-wallpaper internal pages so Light Liquid Glass never blends into white */
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .privacy-card,
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .mg-brief-card,
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .recent-list,
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .fav-squircle,
html[data-theme="light"][data-material="liquid_glass"] body:not(:has(.has-wp)) .group,
html[data-theme="light"][data-material="liquid_glass"] body:not(:has(.has-wp)) .cap-card {{
  background-color: rgba(241, 245, 252, 0.90) !important;
  color: #0F172A !important;
  border: 1px solid rgba(15, 23, 42, 0.12) !important;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.06), inset 0 1px 0 rgba(255, 255, 255, 0.92) !important;
}}
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .nt-glance-chip,
html[data-theme="light"][data-material="liquid_glass"] .newtab-wrap:not(.has-wp) .customize-btn,
html[data-theme="light"][data-material="liquid_glass"] body:not(:has(.has-wp)) .btn-ghost,
html[data-theme="light"][data-material="liquid_glass"] body:not(:has(.has-wp)) .chip,
html[data-theme="light"][data-material="liquid_glass"] body:not(:has(.has-wp)) .seg-btn {{
  background-color: rgba(238, 243, 250, 0.92) !important;
  color: #0F172A !important;
  border: 1px solid rgba(15, 23, 42, 0.14) !important;
}}
html[data-theme="dark"][data-material="liquid_glass"] .group,
html[data-theme="dark"][data-material="liquid_glass"] .privacy-card,
html[data-theme="dark"][data-material="liquid_glass"] .cap-card,
html[data-theme="dark"][data-material="liquid_glass"] .mg-brief-card,
html[data-theme="dark"][data-material="liquid_glass"] .recent-list,
html[data-theme="dark"][data-material="liquid_glass"] .fav-squircle {{
  background-color: rgba(18, 22, 34, 0.68) !important;
  color: #F8FAFC !important;
  border: 1px solid rgba(255, 255, 255, 0.16) !important;
  -webkit-backdrop-filter: blur(28px) saturate(185%) !important;
  backdrop-filter: blur(28px) saturate(185%) !important;
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.42), 0 20px 44px -12px rgba(0, 0, 0, 0.52), inset 0 1px 0 rgba(255, 255, 255, 0.22) !important;
}}
html[data-material="liquid_glass"] .group::after,
html[data-material="liquid_glass"] .privacy-card::after,
html[data-material="liquid_glass"] .cap-card::after {{
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  pointer-events: none;
  z-index: 2;
  background-image: var(--vane-lg-spec, none);
  background-size: 100% 100%;
  opacity: 0.72;
}}
html[data-material="liquid_glass"] .lg-wave-active::before {{
  content: "";
  position: absolute;
  inset: 0;
  border-radius: inherit;
  pointer-events: none;
  z-index: 3;
  opacity: var(--lg-fringe, 0);
  background:
    radial-gradient(ellipse var(--lg-rx, 1px) var(--lg-ry, 1px) at var(--lg-cx, 50%) var(--lg-cy, 50%),
      transparent 72%, rgba(158, 247, 237, 0.55) 86%, rgba(255, 255, 255, 0.82) 93%, rgba(255, 193, 177, 0.45) 100%, transparent 112%);
}}
/* Experimental Clear Lens: ultra-transparent high-refraction glass */
html[data-theme="light"][data-material="liquid_glass"][data-glass-lens="clear"] .group,
html[data-theme="light"][data-material="liquid_glass"][data-glass-lens="clear"] .privacy-card,
html[data-theme="light"][data-material="liquid_glass"][data-glass-lens="clear"] .cap-card,
html[data-theme="light"][data-material="liquid_glass"][data-glass-lens="clear"] .mg-brief-card,
html[data-theme="light"][data-material="liquid_glass"][data-glass-lens="clear"] .recent-list {{
  background-color: rgba(255, 255, 255, 0.24) !important;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.42), 0 12px 32px -8px rgba(0, 0, 0, 0.22), inset 0 1.5px 0 rgba(255, 255, 255, 0.92), inset 1.5px 1.5px 5px rgba(158, 247, 237, 0.22), inset -1.5px -1.5px 5px rgba(255, 193, 177, 0.16) !important;
}}
html[data-theme="dark"][data-material="liquid_glass"][data-glass-lens="clear"] .group,
html[data-theme="dark"][data-material="liquid_glass"][data-glass-lens="clear"] .privacy-card,
html[data-theme="dark"][data-material="liquid_glass"][data-glass-lens="clear"] .cap-card,
html[data-theme="dark"][data-material="liquid_glass"][data-glass-lens="clear"] .mg-brief-card,
html[data-theme="dark"][data-material="liquid_glass"][data-glass-lens="clear"] .recent-list {{
  background-color: rgba(18, 22, 34, 0.28) !important;
  box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.28), 0 18px 40px -10px rgba(0, 0, 0, 0.42), inset 0 1.5px 0 rgba(255, 255, 255, 0.48), inset 1.5px 1.5px 5px rgba(158, 247, 237, 0.22), inset -1.5px -1.5px 5px rgba(255, 193, 177, 0.16) !important;
}}
@media (prefers-reduced-motion: no-preference) {{
  html[data-material="liquid_glass"][data-glass-lens="clear"] .customize-btn,
  html[data-material="liquid_glass"][data-glass-lens="clear"] .nt-glance-chip,
  html[data-material="liquid_glass"][data-glass-lens="clear"] .privacy-card,
  html[data-material="liquid_glass"][data-glass-lens="clear"] .cap-card,
  html[data-material="liquid_glass"][data-glass-lens="clear"] .mg-brief-card {{
    backdrop-filter: blur(14px) saturate(220%) brightness(1.08) url(#vane-lg-refract) !important;
    -webkit-backdrop-filter: blur(14px) saturate(220%) brightness(1.08) url(#vane-lg-refract) !important;
  }}
}}

/* Mica: calm ambient-tinted layered cards, crisp 6px rectangular controls, low GPU cost */
html[data-material="windows_mica"] .btn-primary,
html[data-material="windows_mica"] .btn-ghost,
html[data-material="windows_mica"] .chip,
html[data-material="windows_mica"] .seg-btn,
html[data-material="windows_mica"] .news-region-btn,
html[data-material="windows_mica"] .nt-glance-chip {{
  border-radius: 6px !important;
}}
html[data-material="windows_mica"] .btn-primary,
html[data-material="windows_mica"] .btn-ghost,
html[data-material="windows_mica"] .chip,
html[data-material="windows_mica"] .seg-btn,
html[data-material="windows_mica"] .news-ctrl-btn,
html[data-material="windows_mica"] .news-region-btn,
html[data-material="windows_mica"] .nt-glance-chip,
html[data-material="windows_mica"] .customize-btn,
html[data-material="windows_mica"] .vane-go {{
  background-image: none !important;
  -webkit-backdrop-filter: none !important;
  backdrop-filter: none !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14), 0 1px 2px rgba(0, 0, 0, 0.12) !important;
}}
html[data-material="windows_mica"] .group,
html[data-material="windows_mica"] .privacy-card,
html[data-material="windows_mica"] .cap-card {{
  border-radius: 8px !important;
  -webkit-backdrop-filter: none !important;
  backdrop-filter: none !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.10), 0 2px 8px rgba(0, 0, 0, 0.10) !important;
}}

/* Acrylic: frosted translucency + luminosity + subtle micro-noise grain + crisp hairline */
html[data-material="windows_fluent"] .btn-primary,
html[data-material="windows_fluent"] .btn-ghost,
html[data-material="windows_fluent"] .chip,
html[data-material="windows_fluent"] .seg-btn,
html[data-material="windows_fluent"] .news-region-btn,
html[data-material="windows_fluent"] .nt-glance-chip {{
  border-radius: 6px !important;
}}
html[data-material="windows_fluent"] .btn-primary,
html[data-material="windows_fluent"] .btn-ghost,
html[data-material="windows_fluent"] .chip,
html[data-material="windows_fluent"] .seg-btn,
html[data-material="windows_fluent"] .news-ctrl-btn,
html[data-material="windows_fluent"] .news-region-btn,
html[data-material="windows_fluent"] .nt-glance-chip,
html[data-material="windows_fluent"] .customize-btn,
html[data-material="windows_fluent"] .vane-go {{
  background-image: linear-gradient(180deg, rgba(255, 255, 255, 0.10) 0%, rgba(255, 255, 255, 0.02) 100%) !important;
  -webkit-backdrop-filter: blur(26px) saturate(145%) !important;
  backdrop-filter: blur(26px) saturate(145%) !important;
  border-top-color: rgba(255, 255, 255, 0.26) !important;
  border-bottom-color: rgba(0, 0, 0, 0.34) !important;
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.18) !important;
}}
html[data-material="windows_fluent"] .group,
html[data-material="windows_fluent"] .privacy-card,
html[data-material="windows_fluent"] .cap-card {{
  border-radius: 8px !important;
  -webkit-backdrop-filter: blur(30px) saturate(125%) !important;
  backdrop-filter: blur(30px) saturate(125%) !important;
  background-color: color-mix(in srgb, var(--surface) 82%, transparent) !important;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='64'%3E%3Cfilter id='n'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.90' numOctaves='2' stitchTiles='stitch'/%3E%3CfeColorMatrix type='saturate' values='0'/%3E%3C/filter%3E%3Crect width='64' height='64' filter='url(%23n)' opacity='0.036'/%3E%3C/svg%3E") !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.18), 0 8px 24px rgba(0, 0, 0, 0.18) !important;
}}

/* Opaque Matte: flat hairline on rectangular controls; circular icon buttons keep 999px */
html[data-material="opaque_matte"] .btn-primary,
html[data-material="opaque_matte"] .btn-ghost,
html[data-material="opaque_matte"] .chip,
html[data-material="opaque_matte"] .seg-btn,
html[data-material="opaque_matte"] .news-region-btn,
html[data-material="opaque_matte"] .nt-glance-chip {{
  border-radius: 8px !important;
}}
html[data-material="opaque_matte"] .btn-primary,
html[data-material="opaque_matte"] .btn-ghost,
html[data-material="opaque_matte"] .chip,
html[data-material="opaque_matte"] .seg-btn,
html[data-material="opaque_matte"] .news-ctrl-btn,
html[data-material="opaque_matte"] .news-region-btn,
html[data-material="opaque_matte"] .nt-glance-chip,
html[data-material="opaque_matte"] .customize-btn,
html[data-material="opaque_matte"] .vane-go {{
  background-image: none !important;
  box-shadow: none !important;
  -webkit-backdrop-filter: none !important;
  backdrop-filter: none !important;
}}

/* Material You: pill tonal accent fill, zero resting border */
html[data-material="material_you"] .btn-primary,
html[data-material="material_you"] .btn-ghost,
html[data-material="material_you"] .chip,
html[data-material="material_you"] .seg-btn,
html[data-material="material_you"] .news-ctrl-btn,
html[data-material="material_you"] .news-region-btn,
html[data-material="material_you"] .nt-glance-chip,
html[data-material="material_you"] .customize-btn,
html[data-material="material_you"] .vane-go {{
  border-radius: 999px !important;
  background-image: none !important;
  border-color: transparent !important;
  box-shadow: none !important;
}}
html[data-material="material_you"] .btn-ghost,
html[data-material="material_you"] .chip,
html[data-material="material_you"] .news-ctrl-btn,
html[data-material="material_you"] .news-region-btn,
html[data-material="material_you"] .nt-glance-chip {{
  background-color: color-mix(in srgb, var(--surface) 78%, var(--accent) 22%) !important;
}}
@media (prefers-reduced-motion: reduce) {{
  .cap-card {{ transition: none; }}
  .cap-card:hover {{ transform: none; }}
  *, *::before, *::after {{
    transition-duration: 0.01ms !important;
    animation-duration: 0.01ms !important;
  }}
}}
</style>
</head>
<body>
<svg width="0" height="0" aria-hidden="true" style="position:absolute;pointer-events:none;overflow:hidden">
  <defs>
    <filter id="vane-lg-refract" x="-8%" y="-8%" width="116%" height="116%" color-interpolation-filters="sRGB">
      <feImage id="vane-lg-map" result="dmap" preserveAspectRatio="none" x="0%" y="0%" width="100%" height="100%" href="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='64' height='64'%3E%3Crect width='64' height='64' fill='%23808080'/%3E%3C/svg%3E"/>
      <feDisplacementMap in="SourceGraphic" in2="dmap" scale="22" xChannelSelector="R" yChannelSelector="G" result="dispG"/>
      <feDisplacementMap in="SourceGraphic" in2="dmap" scale="26" xChannelSelector="R" yChannelSelector="G" result="dispR"/>
      <feDisplacementMap in="SourceGraphic" in2="dmap" scale="18" xChannelSelector="R" yChannelSelector="G" result="dispB"/>
      <feColorMatrix in="dispR" type="matrix" values="1 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 1 0" result="rCh"/>
      <feColorMatrix in="dispG" type="matrix" values="0 0 0 0 0  0 1 0 0 0  0 0 0 0 0  0 0 0 1 0" result="gCh"/>
      <feColorMatrix in="dispB" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 1 0 0  0 0 0 1 0" result="bCh"/>
      <feBlend in="rCh" in2="gCh" mode="screen" result="rg"/>
      <feBlend in="rg" in2="bCh" mode="screen"/>
    </filter>
  </defs>
</svg>
{body_html}
<script>
(function() {{
  function post(msg) {{
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage(msg);
    }}
  }}
  // REA-verified rounded-box SDF + Snell's law (IOR 1.46) + concave counter-curve + directional Fresnel rim map
  function installSnellRefractionMap() {{
    try {{
      const feImg = document.getElementById('vane-lg-map');
      if (!feImg) return;
      const probe = document.createElement('div');
      probe.style.cssText = 'backdrop-filter: url(#vane-lg-refract)';
      const supportsUrlFilter = probe.style.backdropFilter && probe.style.backdropFilter.indexOf('url(') >= 0;
      const sz = 128, half = sz * 0.5, rCorner = 28, eta = 1 / 1.46;
      function sdBox(px, py) {{
        const qx = Math.abs(px) - half + rCorner;
        const qy = Math.abs(py) - half + rCorner;
        return Math.min(Math.max(qx, qy), 0) + Math.hypot(Math.max(qx, 0), Math.max(qy, 0)) - rCorner;
      }}
      function smoothstep(e0, e1, v) {{
        const t = Math.max(0, Math.min(1, (v - e0) / (e1 - e0)));
        return t * t * (3 - 2 * t);
      }}
      const c = document.createElement('canvas');
      c.width = sz; c.height = sz;
      const ctx = c.getContext('2d');
      const sc = document.createElement('canvas');
      sc.width = sz; sc.height = sz;
      const sctx = sc.getContext('2d');
      if (!ctx || !sctx) return;
      const img = ctx.createImageData(sz, sz);
      const spec = sctx.createImageData(sz, sz);
      const data = img.data, sdata = spec.data;
      for (let y = 0; y < sz; y++) {{
        const py = y - half + 0.5;
        for (let x = 0; x < sz; x++) {{
          const px = x - half + 0.5;
          const d = sdBox(px, py);
          const depth = Math.max(0, -d);
          const gx = sdBox(px + 0.5, py) - sdBox(px - 0.5, py);
          const gy = sdBox(px, py + 0.5) - sdBox(px, py - 0.5);
          const glen = Math.hypot(gx, gy) || 1e-5;
          const nx = gx / glen, ny = gy / glen;
          const lip = 1 - smoothstep(0, rCorner * 0.68, depth);
          const counter = -0.13 * Math.exp(-Math.pow((depth / rCorner - 0.56) / 0.19, 2));
          const tilt = Math.max(-0.95, Math.min(0.95, 0.91 * lip + counter));
          const nz = Math.sqrt(Math.max(0, 1 - tilt * tilt));
          const k = 1 - eta * eta * (1 - nz * nz);
          let dx = 0, dy = 0;
          if (k > 0) {{
            const scFactor = eta * nz - Math.sqrt(k);
            const rx = scFactor * nx * tilt;
            const ry = scFactor * ny * tilt;
            const rz = -eta + scFactor * nz;
            const denom = Math.max(0.15, -rz);
            dx = Math.max(-1, Math.min(1, rx / denom));
            dy = Math.max(-1, Math.min(1, ry / denom));
          }}
          const idx = (y * sz + x) * 4;
          data[idx] = Math.max(0, Math.min(255, Math.round(128 + dx * 127)));
          data[idx + 1] = Math.max(0, Math.min(255, Math.round(128 + dy * 127)));
          data[idx + 2] = 128;
          data[idx + 3] = 255;
          // Directional Fresnel specular rim PNG (light vector -0.55, -0.83)
          const rimMask = d <= 0 ? (1 - smoothstep(0.5, 4.5, depth)) : 0;
          const dotL = -(-0.55 * nx + -0.83 * ny);
          let sa = 0;
          if (rimMask > 0.001) {{
            sa = dotL > 0
              ? Math.pow(dotL, 1.1) * 0.72 * rimMask
              : Math.pow(-dotL, 1.2) * 0.24 * rimMask;
          }}
          sdata[idx] = 255;
          sdata[idx + 1] = 255;
          sdata[idx + 2] = 255;
          sdata[idx + 3] = Math.max(0, Math.min(255, Math.round(sa * 255)));
        }}
      }}
      if (supportsUrlFilter) {{
        ctx.putImageData(img, 0, 0);
        feImg.setAttribute('href', c.toDataURL('image/png'));
      }}
      sctx.putImageData(spec, 0, 0);
      document.documentElement.style.setProperty('--vane-lg-spec', 'url(' + sc.toDataURL('image/png') + ')');
    }} catch (_) {{}}
  }}
  if (document.documentElement.getAttribute('data-material') === 'liquid_glass') {{
    installSnellRefractionMap();
  }}
  // RAF-throttled pointer-tracking Fresnel caustic sheen + REA elliptical release wave (820ms, aspect 1.22)
  if (window.matchMedia && !window.matchMedia('(prefers-reduced-motion: reduce)').matches) {{
    const lgSel = '.btn-primary, .btn-ghost, .chip, .seg-btn, .news-ctrl-btn, .news-region-btn, .nt-glance-chip, .customize-btn, .vane-go';
    let pendingEv = null, rafQueued = false;
    document.addEventListener('pointermove', function(ev) {{
      if (document.documentElement.getAttribute('data-material') !== 'liquid_glass') return;
      pendingEv = ev;
      if (rafQueued) return;
      rafQueued = true;
      requestAnimationFrame(function() {{
        rafQueued = false;
        const e = pendingEv;
        if (!e) return;
        const el = e.target && e.target.closest ? e.target.closest(lgSel) : null;
        if (!el) return;
        const r = el.getBoundingClientRect();
        if (r.width <= 0 || r.height <= 0) return;
        el.style.setProperty('--mx', (((e.clientX - r.left) / r.width) * 100).toFixed(1) + '%');
        el.style.setProperty('--my', (((e.clientY - r.top) / r.height) * 100).toFixed(1) + '%');
      }});
    }}, {{ passive: true }});
    document.addEventListener('pointerup', function(ev) {{
      if (document.documentElement.getAttribute('data-material') !== 'liquid_glass') return;
      const el = ev.target && ev.target.closest ? ev.target.closest(lgSel) : null;
      if (!el) return;
      const r = el.getBoundingClientRect();
      if (r.width <= 0 || r.height <= 0) return;
      const cx = ev.clientX - r.left, cy = ev.clientY - r.top;
      const reach = Math.hypot(Math.max(cx, r.width - cx), 1.22 * Math.max(cy, r.height - cy));
      el.style.setProperty('--lg-cx', cx.toFixed(1) + 'px');
      el.style.setProperty('--lg-cy', cy.toFixed(1) + 'px');
      el.classList.add('lg-wave-active');
      const start = performance.now();
      function stepWave(now) {{
        const t = Math.min(1, (now - start) / 820);
        const front = (1 - Math.pow(1 - t, 1.65)) * (reach + 36);
        el.style.setProperty('--lg-rx', Math.max(1, front).toFixed(1) + 'px');
        el.style.setProperty('--lg-ry', Math.max(1, front / 1.22).toFixed(1) + 'px');
        el.style.setProperty('--lg-fringe', (0.85 * (1 - t)).toFixed(3));
        if (t < 1) {{
          requestAnimationFrame(stepWave);
        }} else {{
          el.classList.remove('lg-wave-active');
          el.style.setProperty('--lg-fringe', '0');
        }}
      }}
      requestAnimationFrame(stepWave);
    }}, {{ passive: true }});
  }}
  window.vaneCmd = function(cmd) {{
    post("vane_cmd:" + cmd);
  }};
  document.addEventListener("click", function(ev) {{
    if (ev.target && ev.target.closest && ev.target.closest("[data-del-hist], [data-open-new]")) {{
      return;
    }}
    const navEl = ev.target.closest("[data-nav]");
    if (navEl) {{
      ev.preventDefault();
      post("vane_nav:" + navEl.getAttribute("data-nav"));
      return;
    }}
    const cmdEl = ev.target.closest("[data-cmd]");
    if (cmdEl) {{
      ev.preventDefault();
      const cmdVal = cmdEl.getAttribute("data-cmd") || "";
      if (cmdVal === "news_refresh" && window.__vaneNewsLoading) {{
        window.__vaneNewsLoading(true);
      }}
      post("vane_cmd:" + cmdVal);
    }}
  }});
  const searchForm = document.getElementById("vane-search-form");
  if (searchForm) {{
    searchForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const input = document.getElementById("vane-search-input");
      const val = input ? input.value.trim() : "";
      if (val) post("vane_search:" + val);
    }});
  }}
  const blockForm = document.getElementById("vane-block-form");
  if (blockForm) {{
    blockForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const input = document.getElementById("vane-block-input");
      const val = input ? input.value.trim() : "";
      if (val) {{
        post("vane_cmd:block_host:" + val);
        input.value = "";
      }}
    }});
  }}
  const shieldRuleForm = document.getElementById("vane-shield-rule-form");
  if (shieldRuleForm) {{
    shieldRuleForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const input = document.getElementById("vane-shield-rule-input");
      const val = input ? input.value.trim() : "";
      if (val) {{
        post("vane_cmd:shield_add_rule:" + val);
        input.value = "";
      }}
    }});
  }}
  document.querySelectorAll("select[data-shield-site]").forEach(function(sel) {{
    sel.addEventListener("change", function() {{
      const host = sel.getAttribute("data-shield-site") || "";
      if (host) post("vane_cmd:shield_site_mode:" + host + ":" + sel.value);
    }});
  }});
  const veilCustomForm = document.getElementById("vane-veil-custom-form");
  if (veilCustomForm) {{
    veilCustomForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const input = document.getElementById("vane-veil-custom-input");
      const val = input ? input.value.trim() : "";
      if (val) post("vane_cmd:veil_custom_search:" + val);
    }});
  }}
  const veilProxyForm = document.getElementById("vane-veil-proxy-form");
  if (veilProxyForm) {{
    veilProxyForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const input = document.getElementById("vane-veil-proxy-input");
      const val = input ? input.value.trim() : "";
      post("vane_cmd:veil_proxy:" + val);
    }});
  }}
  const histFilter = document.getElementById("history-filter");
  const histGroupRoot = document.getElementById("history-groups");
  const histEmptyFiltered = document.getElementById("history-empty-filtered");
  const clearOpenBtn = document.getElementById("clear-hist-open");
  const clearConfirmBar = document.getElementById("clear-hist-confirm");
  const clearCancelBtn = document.getElementById("clear-hist-cancel");
  if (clearOpenBtn && clearConfirmBar) {{
    clearOpenBtn.addEventListener("click", function() {{
      clearConfirmBar.classList.add("open");
    }});
  }}
  if (clearCancelBtn && clearConfirmBar) {{
    clearCancelBtn.addEventListener("click", function() {{
      clearConfirmBar.classList.remove("open");
    }});
  }}

  function dayKeyAndLabel(tsSecs) {{
    const d = new Date(tsSecs * 1000);
    const now = new Date();
    const startToday = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
    const startItem = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
    const diffDays = Math.round((startToday - startItem) / 86400000);
    if (diffDays <= 0) return {{ key: "today", bucket: "today", label: "Today" }};
    if (diffDays === 1) return {{ key: "yesterday", bucket: "yesterday", label: "Yesterday" }};
    const bucket = diffDays <= 7 ? "week" : "older";
    const key = d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0");
    const label = d.toLocaleDateString(undefined, {{ weekday: "long", month: "short", day: "numeric" }});
    return {{ key, bucket, label }};
  }}

  let activeHistRange = "all";
  let activeDlStatus = "all";

  function applyHistoryGrouping() {{
    if (!histGroupRoot) return;
    const histRaw = document.getElementById("history-raw");
    const rawRows = histRaw ? Array.from(histRaw.querySelectorAll(".h-row")) : [];
    const q = histFilter ? histFilter.value.trim().toLowerCase() : "";
    const groups = new Map();
    let shown = 0;
    rawRows.forEach(function(row) {{
      const hay = row.getAttribute("data-hay") || "";
      const ts = Number(row.getAttribute("data-ts") || 0);
      const info = dayKeyAndLabel(ts);
      const matchQ = !q || hay.indexOf(q) !== -1;
      const matchR = activeHistRange === "all"
        || (activeHistRange === "today" && info.bucket === "today")
        || (activeHistRange === "yesterday" && info.bucket === "yesterday")
        || (activeHistRange === "week" && (info.bucket === "today" || info.bucket === "yesterday" || info.bucket === "week"))
        || (activeHistRange === "older" && info.bucket === "older");
      if (matchQ && matchR) {{
        const tEl = row.querySelector(".h-time");
        if (tEl && ts > 0) {{
          const dt = new Date(ts * 1000);
          tEl.textContent = dt.toLocaleTimeString(undefined, {{ hour: "2-digit", minute: "2-digit" }});
        }}
        if (!groups.has(info.key)) groups.set(info.key, {{ label: info.label, items: [] }});
        groups.get(info.key).items.push(row.cloneNode(true));
        shown++;
      }}
    }});
    histGroupRoot.innerHTML = "";
    groups.forEach(function(g) {{
      const sec = document.createElement("section");
      sec.className = "date-group";
      const h = document.createElement("h2");
      h.className = "date-group-head";
      h.textContent = g.label;
      sec.appendChild(h);
      const card = document.createElement("div");
      card.className = "group-card";
      g.items.forEach(function(node) {{ card.appendChild(node); }});
      sec.appendChild(card);
      histGroupRoot.appendChild(sec);
    }});
    if (histEmptyFiltered) {{
      histEmptyFiltered.style.display = (shown === 0 && rawRows.length > 0) ? "block" : "none";
    }}
  }}

  function applyDownloadFilter() {{
    const rows = Array.from(document.querySelectorAll("[data-dl-row]"));
    if (rows.length === 0) return;
    const dlGroups = document.getElementById("dl-groups");
    const q = histFilter ? histFilter.value.trim().toLowerCase() : "";
    const now = new Date();
    const todayKey = now.getFullYear() + "-" + (now.getMonth() + 1) + "-" + now.getDate();
    const yest = new Date(now.getTime() - 86400000);
    const yestKey = yest.getFullYear() + "-" + (yest.getMonth() + 1) + "-" + yest.getDate();
    if (dlGroups) {{
      Array.from(dlGroups.querySelectorAll(".dl-date-head")).forEach(function(h) {{ h.remove(); }});
    }}
    let lastGroup = "";
    rows.forEach(function(row) {{
      const hay = row.getAttribute("data-hay") || "";
      const st = (row.getAttribute("data-status") || "").toLowerCase();
      const matchQ = !q || hay.indexOf(q) !== -1;
      const matchS = activeDlStatus === "all" || st === activeDlStatus;
      const show = matchQ && matchS;
      row.style.display = show ? "" : "none";
      const ts = Number(row.getAttribute("data-ts") || 0);
      const tEl = row.querySelector(".dl-time");
      if (tEl && ts > 0 && !tEl.getAttribute("data-fmt")) {{
        const dt = new Date(ts * 1000);
        tEl.textContent = dt.toLocaleString(undefined, {{ hour: "2-digit", minute: "2-digit" }});
        tEl.setAttribute("data-fmt", "1");
      }}
      if (show && dlGroups && ts > 0) {{
        const dt = new Date(ts * 1000);
        const key = dt.getFullYear() + "-" + (dt.getMonth() + 1) + "-" + dt.getDate();
        const label = key === todayKey ? "Today" : key === yestKey ? "Yesterday" : dt.toLocaleDateString(undefined, {{ month: "long", day: "numeric", year: "numeric" }});
        if (label !== lastGroup) {{
          const hdr = document.createElement("div");
          hdr.className = "dl-date-head";
          hdr.textContent = label;
          dlGroups.insertBefore(hdr, row);
          lastGroup = label;
        }}
      }}
    }});
  }}

  document.addEventListener("click", function(ev) {{
    const delBtn = ev.target.closest("[data-del-hist]");
    if (delBtn) {{
      ev.stopPropagation();
      ev.preventDefault();
      const cmd = delBtn.getAttribute("data-del-hist");
      const row = delBtn.closest(".h-row");
      if (row) {{
        const histRaw = document.getElementById("history-raw");
        const rawMatch = histRaw ? Array.from(histRaw.querySelectorAll(".h-row")).find(function(r) {{
          return r.getAttribute("data-key") === row.getAttribute("data-key");
        }}) : null;
        if (rawMatch) rawMatch.remove();
        applyHistoryGrouping();
      }}
      post("vane_cmd:" + cmd);
      return;
    }}
    const newTabBtn = ev.target.closest("[data-open-new]");
    if (newTabBtn) {{
      ev.stopPropagation();
      ev.preventDefault();
      post("vane_cmd:open_new_tab:" + newTabBtn.getAttribute("data-open-new"));
      return;
    }}
    const rngBtn = ev.target.closest("[data-hist-range]");
    if (rngBtn) {{
      activeHistRange = rngBtn.getAttribute("data-hist-range") || "all";
      document.querySelectorAll("[data-hist-range]").forEach(function(b) {{
        b.classList.toggle("active", b === rngBtn);
      }});
      applyHistoryGrouping();
      return;
    }}
    const dlBtn = ev.target.closest("[data-dl-filter]");
    if (dlBtn) {{
      activeDlStatus = dlBtn.getAttribute("data-dl-filter") || "all";
      document.querySelectorAll("[data-dl-filter]").forEach(function(b) {{
        b.classList.toggle("active", b === dlBtn);
      }});
      applyDownloadFilter();
      return;
    }}
  }});

  if (histFilter) {{
    histFilter.addEventListener("input", function() {{
      if (histGroupRoot) {{
        applyHistoryGrouping();
      }} else {{
        applyDownloadFilter();
      }}
    }});
  }}
  const custBtn = document.getElementById("customize-toggle");
  const custPop = document.getElementById("customize-popover");
  const custClose = document.getElementById("customize-close");
  if (custBtn && custPop) {{
    custBtn.addEventListener("click", function(ev) {{
      ev.stopPropagation();
      custPop.classList.toggle("open");
    }});
    if (custClose) {{
      custClose.addEventListener("click", function(ev) {{
        ev.stopPropagation();
        custPop.classList.remove("open");
      }});
    }}
    document.addEventListener("click", function(ev) {{
      if (!custPop.contains(ev.target) && ev.target !== custBtn) {{
        custPop.classList.remove("open");
      }}
    }});
  }}
  document.addEventListener("click", function(ev) {{
    const catBtn = ev.target.closest("[data-news-cat]");
    if (catBtn) {{
      const cat = catBtn.getAttribute("data-news-cat") || "all";
      document.querySelectorAll("[data-news-cat]").forEach(function(b) {{
        b.classList.toggle("active", b === catBtn);
      }});
      if (window.__vaneNewsLoading) window.__vaneNewsLoading(true);
      post("vane_cmd:news_category:" + cat);
      return;
    }}
    const regBtnHit = ev.target.closest("[id='vane-news-region-btn']");
    if (regBtnHit) {{
      ev.stopPropagation();
      const wrap = document.getElementById("vane-news-region");
      if (wrap) {{
        const willOpen = !wrap.classList.contains("open");
        wrap.classList.toggle("open", willOpen);
        regBtnHit.setAttribute("aria-expanded", willOpen ? "true" : "false");
      }}
      return;
    }}
    const regOpt = ev.target.closest(".news-region-opt[data-region]");
    if (regOpt) {{
      ev.stopPropagation();
      const wrap = document.getElementById("vane-news-region");
      const btn = document.getElementById("vane-news-region-btn");
      const code = regOpt.getAttribute("data-region") || "global";
      const lbl = btn ? btn.querySelector(".news-region-lbl") : null;
      const nameEl = regOpt.querySelector("span");
      if (lbl && nameEl) lbl.textContent = nameEl.textContent;
      if (wrap) wrap.classList.remove("open");
      if (btn) btn.setAttribute("aria-expanded", "false");
      if (window.__vaneNewsLoading) window.__vaneNewsLoading(true);
      post("vane_cmd:news_region:" + code);
      return;
    }}
    const openWrap = document.getElementById("vane-news-region");
    if (openWrap && !openWrap.contains(ev.target)) {{
      openWrap.classList.remove("open");
      const b = document.getElementById("vane-news-region-btn");
      if (b) b.setAttribute("aria-expanded", "false");
    }}
  }});
  document.addEventListener("keydown", function(ev) {{
    const wrap = document.getElementById("vane-news-region");
    if (!wrap || !wrap.contains(document.activeElement)) return;
    const btn = document.getElementById("vane-news-region-btn");
    const opts = Array.prototype.slice.call(wrap.querySelectorAll(".news-region-opt"));
    if (ev.key === "Escape" && wrap.classList.contains("open")) {{
      ev.preventDefault();
      wrap.classList.remove("open");
      if (btn) {{ btn.setAttribute("aria-expanded", "false"); btn.focus(); }}
      return;
    }}
    if (ev.key === "ArrowDown" || ev.key === "ArrowUp") {{
      ev.preventDefault();
      if (!wrap.classList.contains("open")) {{
        wrap.classList.add("open");
        if (btn) btn.setAttribute("aria-expanded", "true");
        const curIdx = opts.findIndex(function(o) {{ return o.classList.contains("active"); }});
        const target = opts[curIdx >= 0 ? curIdx : 0];
        if (target) target.focus();
        return;
      }}
      if (!opts.length) return;
      const idx = opts.indexOf(document.activeElement);
      const step = ev.key === "ArrowDown" ? 1 : -1;
      const next = idx < 0 ? (step > 0 ? 0 : opts.length - 1) : (idx + step + opts.length) % opts.length;
      opts[next].focus();
    }}
  }});
  const cwsForm = document.getElementById("vane-cws-form");
  if (cwsForm) {{
    cwsForm.addEventListener("submit", function(ev) {{
      ev.preventDefault();
      const inp = document.getElementById("vane-cws-input");
      const val = inp ? inp.value.trim() : "";
      if (val) post("vane_cmd:cws_install:" + val);
    }});
  }}
  const colorPick = document.getElementById("vane-custom-color");
  if (colorPick) {{
    colorPick.addEventListener("change", function() {{
      post("vane_cmd:custom_color:" + colorPick.value);
    }});
  }}
  document.querySelectorAll("[data-color-part]").forEach(function(inp) {{
    inp.addEventListener("change", function() {{
      const part = inp.getAttribute("data-color-part");
      post("vane_cmd:custom_color_part:" + part + ":" + inp.value);
    }});
  }});
  // Interactive Featured News Carousel
  // Live At a Glance date, greeting, and clock updater
  const glanceDate = document.getElementById("vane-glance-date");
  const glanceGreet = document.getElementById("vane-glance-greeting");
  const glanceTime = document.getElementById("vane-glance-time");
  if (glanceDate || glanceTime) {{
    function updateGlance() {{
      const now = new Date();
      if (glanceDate) {{
        glanceDate.textContent = now.toLocaleDateString(undefined, {{
          weekday: "long",
          month: "short",
          day: "numeric"
        }});
      }}
      if (glanceGreet) {{
        const h = now.getHours();
        glanceGreet.textContent = h < 12 ? "Good morning" : (h < 18 ? "Good afternoon" : "Good evening");
      }}
      if (glanceTime) {{
        const hh = String(now.getHours()).padStart(2, "0");
        const mm = String(now.getMinutes()).padStart(2, "0");
        glanceTime.textContent = hh + ":" + mm;
      }}
    }}
    updateGlance();
    setInterval(updateGlance, 15000);
  }}
  function initMediaInsights() {{
    if (window.__vaneCarouselTimer) {{
      clearInterval(window.__vaneCarouselTimer);
      window.__vaneCarouselTimer = null;
    }}
    const carousel = document.getElementById("vane-news-carousel");
    if (carousel) {{
      const slides = Array.from(carousel.querySelectorAll(".mg-slide"));
      const dots = Array.from(carousel.querySelectorAll(".mg-dot"));
      const countEl = carousel.querySelector(".mg-count");
      const progFill = carousel.querySelector(".mg-prog-fill");
      let idx = 0;
      let paused = false;
      function restartProgress() {{
        if (!progFill) return;
        progFill.classList.remove("running");
        void progFill.offsetWidth;
        if (slides.length > 1) progFill.classList.add("running");
      }}
      function showSlide(next) {{
        if (slides.length === 0) return;
        idx = (next + slides.length) % slides.length;
        slides.forEach(function(s, i) {{ s.classList.toggle("active", i === idx); }});
        dots.forEach(function(d, i) {{ d.classList.toggle("active", i === idx); }});
        if (countEl) countEl.textContent = (idx + 1) + " / " + slides.length;
        restartProgress();
      }}
      const prevBtn = carousel.querySelector(".mg-arrow.prev");
      const nextBtn = carousel.querySelector(".mg-arrow.next");
      if (prevBtn) prevBtn.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(idx - 1); }});
      if (nextBtn) nextBtn.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(idx + 1); }});
      dots.forEach(function(d, i) {{
        d.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(i); }});
      }});
      carousel.addEventListener("keydown", function(e) {{
        if (e.key === "ArrowLeft") {{ e.preventDefault(); showSlide(idx - 1); }}
        else if (e.key === "ArrowRight") {{ e.preventDefault(); showSlide(idx + 1); }}
      }});
      const setCarouselRate = function(rate) {{
        if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
        if (typeof carousel.getAnimations === 'function') {{
          carousel.getAnimations({{ subtree: true }}).forEach(function(a) {{
            try {{ a.updatePlaybackRate(rate); }} catch (_) {{}}
          }});
        }}
      }};
      carousel.addEventListener("mouseenter", function() {{ paused = true; setCarouselRate(0.25); }});
      carousel.addEventListener("mouseleave", function() {{ paused = false; setCarouselRate(1.0); }});
      restartProgress();
      if (slides.length > 1) {{
        window.__vaneCarouselTimer = setInterval(function() {{
          if (!paused) showSlide(idx + 1);
        }}, 7000);
      }}
    }}
    const newsGrid = document.getElementById("vane-news-grid");
    const newsPager = document.getElementById("vane-news-pager");
    if (newsGrid && newsPager) {{
      const bands = Array.from(newsGrid.querySelectorAll(".mg-band"));
      const pageSize = 2;
      const totalPages = Math.max(1, Math.ceil(bands.length / pageSize));
      let curPage = 1;
      let showAll = false;
      function renderNewsPage() {{
        bands.forEach(function(b, i) {{
          const vis = showAll || (i >= (curPage - 1) * pageSize && i < curPage * pageSize);
          b.classList.toggle("pg-hidden", !vis);
        }});
        newsPager.innerHTML = "";
        if (totalPages > 1) {{
          const seg = document.createElement("div");
          seg.className = "news-pager-seg";
          for (let p = 1; p <= totalPages; p++) {{
            const b = document.createElement("button");
            b.type = "button";
            b.className = "news-pg-btn" + (!showAll && p === curPage ? " active" : "");
            b.textContent = String(p);
            b.addEventListener("click", function() {{ showAll = false; curPage = p; renderNewsPage(); }});
            seg.appendChild(b);
          }}
          newsPager.appendChild(seg);
          const more = document.createElement("button");
          more.type = "button";
          more.className = "news-more-btn";
          more.innerHTML = showAll
            ? 'Show Less <svg width="12" height="12" viewBox="0 0 24 24" fill="none"><path d="M6 15l6-6 6 6" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>'
            : 'Show More <svg width="12" height="12" viewBox="0 0 24 24" fill="none"><path d="M6 9l6 6 6-6" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/></svg>';
          more.addEventListener("click", function() {{ showAll = !showAll; curPage = 1; renderNewsPage(); }});
          newsPager.appendChild(more);
        }}
      }}
      renderNewsPage();
    }}
  }}
  window.__vaneNewsLoading = function(on) {{
    const h = document.getElementById("vane-media-insights-host");
    if (h) h.classList.toggle("mi-loading", !!on);
  }};
  window.__vanePatchNews = function(html) {{
    const h = document.getElementById("vane-media-insights-host");
    if (!h) return;
    if (window.__vaneCarouselTimer) {{
      clearInterval(window.__vaneCarouselTimer);
      window.__vaneCarouselTimer = null;
    }}
    h.innerHTML = html;
    initMediaInsights();
    requestAnimationFrame(function() {{
      h.classList.remove("mi-loading");
    }});
  }};
  initMediaInsights();
  // Live Start Page Search suggestions dropdown (powered by Vane Command + History + Web Suggest)
  const ntInput = document.getElementById("vane-search-input");
  const ntDrop = document.getElementById("vane-nt-dropdown");
  if (ntInput && ntDrop) {{
    let sugTimer = null;
    let selIdx = -1;
    ntInput.addEventListener("input", function() {{
      const q = ntInput.value.trim();
      selIdx = -1;
      clearTimeout(sugTimer);
      if (!q) {{
        sugTimer = setTimeout(function() {{ post("vane_nt_suggest:"); }}, 60);
      }} else {{
        sugTimer = setTimeout(function() {{ post("vane_nt_suggest:" + q); }}, 90);
      }}
    }});
    ntInput.addEventListener("click", function() {{
      post("vane_nt_suggest:" + ntInput.value.trim());
    }});
    ntInput.addEventListener("keydown", function(ev) {{
      const rows = Array.from(ntDrop.querySelectorAll(".nt-sug-row"));
      if (ev.key === "Escape") {{ ntDrop.classList.remove("open"); selIdx = -1; }}
      else if (ev.key === "ArrowDown" && rows.length) {{
        ev.preventDefault();
        selIdx = (selIdx + 1) % rows.length;
        rows.forEach(function(r, i) {{ r.classList.toggle("sel", i === selIdx); }});
      }} else if (ev.key === "ArrowUp" && rows.length) {{
        ev.preventDefault();
        selIdx = selIdx <= 0 ? rows.length - 1 : selIdx - 1;
        rows.forEach(function(r, i) {{ r.classList.toggle("sel", i === selIdx); }});
      }} else if (ev.key === "Enter" && selIdx >= 0 && rows[selIdx]) {{
        ev.preventDefault();
        rows[selIdx].click();
      }}
    }});
    document.addEventListener("click", function(ev) {{
      if (!ntDrop.contains(ev.target) && ev.target !== ntInput) {{
        ntDrop.classList.remove("open");
      }}
    }});
    window.__vaneShowNewtabSuggestions = function(payload) {{
      try {{
        const data = typeof payload === "string" ? JSON.parse(payload) : payload;
        ntDrop.innerHTML = "";
        let count = 0;
        if (data.answer && data.answer.result) {{
          const cmd = document.createElement("div");
          cmd.className = "nt-sug-cmd";
          cmd.innerHTML = '<div style="display:flex;align-items:center;gap:10px;"><span class="nt-sug-ic" style="background:var(--accent-soft);color:var(--accent);"><svg width="14" height="14" viewBox="0 0 24 24" fill="none"><path d="M13 2L3 14h7l-1 8 10-12h-7z" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg></span><div><div style="font-size:17px;font-weight:700;">' + String(data.answer.result).replace(/</g,"&lt;") + '</div><div style="font-size:11px;color:var(--nt-muted);">' + String(data.answer.subtitle || "").replace(/</g,"&lt;") + '</div></div></div><span style="font-size:11px;font-weight:600;color:var(--accent);background:var(--accent-soft);padding:3px 9px;border-radius:999px;">Copy</span>';
          cmd.addEventListener("click", function() {{
            if (navigator.clipboard) navigator.clipboard.writeText(String(data.answer.copy || data.answer.result)).catch(function(){{}});
            ntDrop.classList.remove("open");
          }});
          ntDrop.appendChild(cmd);
          count++;
        }}
        function kindSvg(kind) {{
          if (kind === "tab") return '<svg width="13" height="13" viewBox="0 0 24 24" fill="none"><rect x="3" y="5" width="18" height="14" rx="2.5" stroke="currentColor" stroke-width="2"/><path d="M3 9h18" stroke="currentColor" stroke-width="1.8"/></svg>';
          if (kind === "bookmark") return '<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><path d="M12 2.5l2.9 6 6.6.9-4.8 4.6 1.2 6.5L12 17.4 6.1 20.5l1.2-6.5L2.5 9.4l6.6-.9z"/></svg>';
          if (kind === "history") return '<svg width="13" height="13" viewBox="0 0 24 24" fill="none"><circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.9"/><path d="M12 7.5v5l3.2 2" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/></svg>';
          return '<svg width="13" height="13" viewBox="0 0 24 24" fill="none"><circle cx="11" cy="11" r="6.5" stroke="currentColor" stroke-width="2"/><path d="M16 16l4.5 4.5" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>';
        }}
        (data.items || []).forEach(function(item) {{
          const b = document.createElement("button");
          b.type = "button";
          b.className = "nt-sug-row";
          const kind = String(item.kind || (item.url ? "history" : "search"));
          const host = String(item.host || "").trim();
          const escLabel = String(item.label || "").replace(/</g,"&lt;");
          const escSub = String(item.sub || "").replace(/</g,"&lt;");
          const icHtml = host && host.includes(".")
            ? '<span class="nt-sug-ic"><img src="https://www.google.com/s2/favicons?domain=' + encodeURIComponent(host) + '&sz=64" alt="" style="width:15px;height:15px;border-radius:3px;" onerror="this.style.display=\'none\';this.nextElementSibling.style.display=\'inline-flex\';"><span style="display:none;align-items:center;justify-content:center;">' + kindSvg(kind) + '</span></span>'
            : '<span class="nt-sug-ic" style="color:' + (kind === "bookmark" ? "rgb(217,119,6)" : kind === "tab" ? "var(--accent)" : "var(--nt-muted)") + ';">' + kindSvg(kind) + '</span>';
          const badgeHtml = kind === "tab"
            ? '<span class="nt-sug-pill">Switch to tab</span>'
            : kind === "bookmark"
              ? '<span class="nt-sug-badge">Bookmark</span>'
              : kind === "history"
                ? '<span class="nt-sug-badge">' + (escSub || "History") + '</span>'
                : '<span class="nt-sug-sub">' + escSub + '</span>';
          b.innerHTML = '<span style="display:flex;align-items:center;gap:10px;min-width:0;flex:1;">' + icHtml + '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + escLabel + '</span></span>' + badgeHtml;
          b.addEventListener("click", function() {{
            ntDrop.classList.remove("open");
            if (item.url) post("vane_nav:" + item.url);
            else if (item.query) post("vane_search:" + item.query);
          }});
          ntDrop.appendChild(b);
          count++;
        }});
        ntDrop.classList.toggle("open", count > 0);
      }} catch(_){{}}
    }};
  }}
  // Extensions live check/install progress banner hook
  window.__vaneExtProgress = function(state, pct, msg) {{
    const card = document.getElementById("vane-ext-progress");
    if (!card) return;
    card.style.display = "flex";
    card.setAttribute("data-state", state || "working");
    const fill = document.getElementById("vane-ext-prog-fill");
    const txt = document.getElementById("vane-ext-prog-msg");
    const pctEl = document.getElementById("vane-ext-prog-pct");
    const clamped = Math.max(0, Math.min(100, Number(pct) || 0));
    if (fill) {{
      fill.style.width = clamped + "%";
      fill.style.background = state === "error" ? "var(--err)" : state === "done" ? "rgb(22,163,74)" : "var(--accent)";
    }}
    if (txt && msg) txt.textContent = String(msg);
    if (pctEl) pctEl.textContent = state === "done" ? "Done" : state === "error" ? "Error" : (Math.round(clamped) + "%");
  }};
  const extDismiss = document.getElementById("vane-ext-prog-close");
  if (extDismiss) {{
    extDismiss.addEventListener("click", function() {{
      const card = document.getElementById("vane-ext-progress");
      if (card) card.style.display = "none";
    }});
  }}
  document.querySelectorAll('[data-cmd="ext_check_updates"], [data-cmd^="cws_install:"], [data-cmd^="ext_update:"]').forEach(function(btn) {{
    btn.addEventListener("click", function() {{
      const cmd = btn.getAttribute("data-cmd") || "";
      if (cmd === "ext_check_updates") window.__vaneExtProgress("working", 14, "Checking Chrome Web Store for extension updates...");
      else window.__vaneExtProgress("working", 22, "Downloading package from Chrome Web Store...");
    }});
  }});
  if (cwsForm) {{
    cwsForm.addEventListener("submit", function() {{
      window.__vaneExtProgress("working", 20, "Downloading extension from Chrome Web Store...");
    }});
  }}
  // News pagination is initialized inside initMediaInsights() for zero-reload updates
  // Revamped Extensions Manager: search, rail tabs, CWS drawer & Details modal
  const extSearch = document.getElementById("vane-ext-search");
  if (extSearch) {{
    extSearch.addEventListener("input", function() {{
      const q = extSearch.value.trim().toLowerCase();
      document.querySelectorAll(".ext-card, .cws-card").forEach(function(card) {{
        const hay = (card.getAttribute("data-search") || card.textContent || "").toLowerCase();
        card.style.display = !q || hay.includes(q) ? "" : "none";
      }});
    }});
  }}
  document.querySelectorAll("[data-ext-view]").forEach(function(btn) {{
    btn.addEventListener("click", function() {{
      const target = btn.getAttribute("data-ext-view");
      document.querySelectorAll("[data-ext-view]").forEach(function(b) {{
        b.classList.toggle("active", b === btn);
      }});
      document.querySelectorAll(".ext-view-pane").forEach(function(p) {{
        p.classList.toggle("active", p.id === "ext-view-" + target);
      }});
    }});
  }});
  const drawerBtn = document.getElementById("btn-ext-install-drawer");
  const cwsDrawer = document.getElementById("vane-cws-drawer");
  if (drawerBtn && cwsDrawer) {{
    drawerBtn.addEventListener("click", function() {{
      cwsDrawer.classList.toggle("open");
      if (cwsDrawer.classList.contains("open")) {{
        const inp = document.getElementById("vane-cws-input");
        if (inp) inp.focus();
      }}
    }});
  }}
  const extModal = document.getElementById("vane-ext-details-modal");
  if (extModal) {{
    const mName = document.getElementById("ext-m-name");
    const mVer = document.getElementById("ext-m-ver");
    const mDesc = document.getElementById("ext-m-desc");
    const mId = document.getElementById("ext-m-id");
    const mMv = document.getElementById("ext-m-mv");
    const mPath = document.getElementById("ext-m-path");
    const mPerms = document.getElementById("ext-m-perms");
    const mHosts = document.getElementById("ext-m-hosts");
    const mIcon = document.getElementById("ext-m-icon");
    const mToggle = document.getElementById("ext-m-toggle");
    const mPin = document.getElementById("ext-m-pin");
    const mUpdate = document.getElementById("ext-m-update");
    const mDash = document.getElementById("ext-m-dash");
    const mRemove = document.getElementById("ext-m-remove");
    function closeModal() {{ extModal.classList.remove("open"); }}
    document.querySelectorAll("[data-ext-details]").forEach(function(btn) {{
      btn.addEventListener("click", function() {{
        const id = btn.getAttribute("data-id") || "";
        const enabled = btn.getAttribute("data-enabled") === "1";
        const pinned = btn.getAttribute("data-pinned") === "1";
        const hasDash = btn.getAttribute("data-dash") === "1";
        const iconUri = btn.getAttribute("data-icon") || "";
        const nm = btn.getAttribute("data-name") || id;
        if (mName) mName.textContent = nm;
        if (mVer) mVer.textContent = "Version " + (btn.getAttribute("data-ver") || "0.0.0");
        if (mDesc) mDesc.textContent = btn.getAttribute("data-desc") || "No description provided.";
        if (mId) mId.textContent = btn.getAttribute("data-cws-id") || id;
        if (mMv) mMv.textContent = btn.getAttribute("data-mv") || "MV3";
        if (mPath) mPath.textContent = btn.getAttribute("data-path") || "";
        if (mPerms) mPerms.textContent = btn.getAttribute("data-perms") || "Standard extension permissions";
        if (mHosts) mHosts.textContent = btn.getAttribute("data-hosts") || "All matching pages";
        if (mIcon) {{
          mIcon.innerHTML = "";
          if (iconUri) {{
            const im = document.createElement("img");
            im.src = iconUri;
            im.alt = "";
            mIcon.appendChild(im);
          }} else {{
            mIcon.textContent = nm.trim().charAt(0).toUpperCase() || "E";
          }}
        }}
        if (mToggle) {{
          mToggle.textContent = enabled ? "Disable" : "Enable";
          mToggle.onclick = function() {{ post("vane_cmd:ext_toggle:" + id); closeModal(); }};
        }}
        if (mPin) {{
          mPin.textContent = pinned ? "Unpin" : "Pin to Toolbar";
          mPin.onclick = function() {{ post("vane_cmd:ext_pin:" + id); closeModal(); }};
        }}
        if (mUpdate) {{
          mUpdate.onclick = function() {{
            if (window.__vaneExtProgress) window.__vaneExtProgress("working", 22, "Updating " + nm + "...");
            post("vane_cmd:ext_update:" + id);
            closeModal();
          }};
        }}
        if (mDash) {{
          mDash.style.display = hasDash ? "inline-flex" : "none";
          mDash.onclick = function() {{ post("vane_cmd:open_ubol_dashboard"); closeModal(); }};
        }}
        if (mRemove) {{
          mRemove.onclick = function() {{ post("vane_cmd:ext_remove:" + id); closeModal(); }};
        }}
        extModal.classList.add("open");
      }});
    }});
    const mClose = document.getElementById("ext-m-close");
    if (mClose) mClose.addEventListener("click", closeModal);
    extModal.addEventListener("click", function(ev) {{ if (ev.target === extModal) closeModal(); }});
    document.addEventListener("keydown", function(ev) {{ if (ev.key === "Escape") closeModal(); }});
  }}
  applyHistoryGrouping();
  applyDownloadFilter();
}})();
</script>
</body>
</html>"#
    )
}

fn page_nav(active: &str) -> String {
    let items = [
        ("New Tab", "vane://newtab"),
        ("Shield", "vane://shield"),
        ("History", "vane://history"),
        ("Downloads", "vane://downloads"),
        ("Captures", "vane://captures"),
        ("Extensions", "vane://extensions"),
        ("Notes", "vane://notes"),
        ("Inspector", "vane://inspector"),
        ("Settings", "vane://settings"),
    ];
    let mut html = String::from(r#"<nav class="page-nav" aria-label="Vane pages">"#);
    for (label, url) in items {
        let cls = if url == active { "tab-link active" } else { "tab-link" };
        html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-nav="{url}">{label}</button>"#
        ));
    }
    html.push_str("</nav>");
    html
}

fn favicon_or_emblem_html(title: &str, url: &str) -> String {
    let lu = url.trim().to_ascii_lowercase();
    if lu.starts_with("vane://") || lu.starts_with("about:") {
        return site_emblem_svg(title, url);
    }
    let host = host_label(url);
    if host.contains('.') {
        let eh = html_escape(&host);
        format!(
            r#"<img class="fav-img" src="https://www.google.com/s2/favicons?domain={eh}&sz=128" alt="" loading="eager" onerror="this.style.display='none';this.nextElementSibling.style.display='inline-flex';"><span style="display:none;align-items:center;justify-content:center;">{}</span>"#,
            site_emblem_svg(title, url)
        )
    } else {
        site_emblem_svg(title, url)
    }
}

/// Builds only the Start Page Media Insights section so category, region,
/// mode, and refresh actions can patch the DOM in place without reloading.
pub fn build_media_insights_html(data: &InternalPageData) -> String {
    if data.is_private || data.news_feed_mode_id == "off" {
        return String::new();
    }
    let mode_off = if data.news_feed_mode_id == "off" { "active" } else { "" };
    let mode_part = if data.news_feed_mode_id == "partial" { "active" } else { "" };
    let mode_full = if data.news_feed_mode_id == "full" { "active" } else { "" };
    let mode_seg = format!(
        r#"<div class="sf-seg" role="group" aria-label="Media Insights display"><button type="button" class="{mode_off}" data-cmd="news_mode:off" title="Hide Media Insights" aria-label="Hide Media Insights"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M17.94 17.94A10.07 10.07 0 0 1 12 20c-7 0-11-8-11-8a18.45 18.45 0 0 1 5.06-5.94"/><path d="M9.9 4.24A9.12 9.12 0 0 1 12 4c7 0 11 8 11 8a18.5 18.5 0 0 1-2.16 3.19"/><line x1="1" y1="1" x2="23" y2="23"/></svg></button><button type="button" class="{mode_part}" data-cmd="news_mode:partial" title="Compact list view" aria-label="Compact list view"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1" fill="currentColor" stroke="none"/><circle cx="4" cy="12" r="1" fill="currentColor" stroke="none"/><circle cx="4" cy="18" r="1" fill="currentColor" stroke="none"/></svg></button><button type="button" class="{mode_full}" data-cmd="news_mode:full" title="Full magazine view" aria-label="Full magazine view"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/></svg></button></div>"#
    );

    let reg_opts: String = crate::news::NEWS_REGIONS
        .iter()
        .map(|(code, label)| {
            let is_sel = data.news_region.eq_ignore_ascii_case(code);
            let sel_cls = if is_sel { " active" } else { "" };
            let check_svg = if is_sel {
                r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><polyline points="20 6 9 17 4 12"/></svg>"#
            } else {
                ""
            };
            format!(
                r#"<button type="button" class="news-region-opt{sel_cls}" role="option" aria-selected="{is_sel}" data-region="{code}"><span>{label}</span>{check_svg}</button>"#
            )
        })
        .collect();
    let region_label = crate::news::NEWS_REGIONS
        .iter()
        .find(|(code, _)| data.news_region.eq_ignore_ascii_case(code))
        .map(|(_, label)| *label)
        .unwrap_or("Global");
    let region_label_escaped = html_escape(region_label);
    let story_count = data.news_items.len();
    let refresh_btn = r#"<button type="button" class="news-ctrl-btn" data-cmd="news_refresh" title="Refresh stories" aria-label="Refresh stories"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-2.6-6.4L21 8"/><path d="M21 3v5h-5"/></svg></button>"#;
    let region_select = format!(
        r#"<div id="vane-news-region" class="news-region-wrap"><button type="button" id="vane-news-region-btn" class="news-region-btn" aria-haspopup="listbox" aria-expanded="false" aria-label="News region"><span class="news-region-lbl">{region_label_escaped}</span><svg class="news-region-chev" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg></button><div id="vane-news-region-menu" class="news-region-menu" role="listbox" aria-label="News region">{reg_opts}</div></div>"#
    );

    let ext_icon = r#"<span class="mg-ext" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17L17 7M10 7h7v7"/></svg></span>"#;
    let cta_icon = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6"/></svg>"#;

    let render_cover = |it: &(String, String, String, String, String, String)| -> String {
        let (title, url, source, category, published, image_url) = it;
        let dt = if published.is_empty() {
            html_escape(source)
        } else {
            format!("{} · {}", html_escape(source), html_escape(published))
        };
        let img = if !image_url.trim().is_empty() {
            format!(
                r#"<img src="{}" alt="" loading="lazy" onerror="this.style.display='none';">"#,
                html_escape(image_url)
            )
        } else {
            String::new()
        };
        format!(
            r#"<button type="button" class="mg-cover" data-nav="{}">{img}<div class="mg-scrim"><div class="mg-top-row"><span class="mg-badge">{}</span>{ext_icon}</div><div class="mg-bottom"><p class="mg-title">{}</p><div class="mg-foot"><span class="mg-meta">{dt}</span><span class="mg-read-pill">Read story{cta_icon}</span></div></div></div></button>"#,
            html_escape(url),
            html_escape(category),
            html_escape(title),
        )
    };

    let render_spot = |it: &(String, String, String, String, String, String)| -> String {
        let (title, url, source, category, published, image_url) = it;
        let dt = if published.is_empty() {
            html_escape(source)
        } else {
            format!("{} · {}", html_escape(source), html_escape(published))
        };
        let img = if !image_url.trim().is_empty() {
            format!(
                r#"<img src="{}" alt="" loading="lazy" onerror="this.style.display='none';">"#,
                html_escape(image_url)
            )
        } else {
            String::new()
        };
        format!(
            r#"<button type="button" class="mg-spot" data-nav="{}">{img}<div class="mg-spot-scrim"><div class="mg-top-row"><span class="mg-badge">{}</span>{ext_icon}</div><div class="mg-bottom"><p class="mg-spot-title">{}</p><span class="mg-meta">{dt}</span></div></div></button>"#,
            html_escape(url),
            html_escape(category),
            html_escape(title),
        )
    };

    let render_brief = |heading: &str, sub: &str, items: &[(String, String, String, String, String, String)]| -> String {
        let mut rows = String::new();
        for (title, url, source, category, published, image_url) in items {
            let dt = if published.is_empty() {
                format!("{} · {}", html_escape(source), html_escape(category))
            } else {
                format!("{} · {}", html_escape(source), html_escape(published))
            };
            let thumb = if !image_url.trim().is_empty() {
                format!(
                    r#"<div class="mg-brief-thumb"><img src="{}" alt="" loading="lazy" onerror="this.parentElement.style.display='none';"></div>"#,
                    html_escape(image_url)
                )
            } else {
                String::new()
            };
            rows.push_str(&format!(
                r#"<button type="button" class="mg-brief-row" data-nav="{}">{thumb}<span class="mg-brief-meta"><span class="mg-brief-title">{}</span><span class="mg-brief-src">{dt}</span></span></button>"#,
                html_escape(url),
                html_escape(title),
            ));
        }
        format!(
            r#"<div class="mg-brief-card"><div class="mg-brief-head"><span class="mg-brief-label">{heading}</span><span class="mg-brief-sub">{sub}</span></div><div class="mg-brief-list">{rows}</div></div>"#
        )
    };

    let body_cards = if data.news_items.is_empty() {
        r#"<div class="recent-list" style="margin-top:14px;"><div class="recent-row" style="cursor:default;"><span class="recent-card-meta"><span class="recent-card-title" style="font-weight:500;color:var(--nt-muted);">Fetching curated stories for your region &amp; category with zero tracking.</span></span><button type="button" class="glass-pill" data-cmd="news_refresh">Refresh</button></div></div>"#.to_string()
    } else if data.news_feed_mode_id == "partial" {
        let mut rows = String::from(r#"<div class="recent-list" style="margin-top:14px;">"#);
        for (title, url, source, category, published, image_url) in data.news_items.iter().take(4) {
            let meta = if published.is_empty() {
                format!("{source} · {category}")
            } else {
                format!("{source} · {published}")
            };
            let thumb = if !image_url.trim().is_empty() {
                format!(
                    r#"<img class="news-thumb" src="{}" alt="" loading="lazy" onerror="this.style.display='none';">"#,
                    html_escape(image_url)
                )
            } else {
                format!(r#"<span class="news-cat">{}</span>"#, html_escape(category))
            };
            rows.push_str(&format!(
                r#"<button type="button" class="recent-row" data-nav="{}">{thumb}<span class="recent-card-meta"><span class="recent-card-title">{}</span><span class="recent-card-host">{}</span></span></button>"#,
                html_escape(url),
                html_escape(title),
                html_escape(&meta),
            ));
        }
        rows.push_str("</div>");
        rows
    } else {
        fn news_category_svg(cid: &str) -> &'static str {
            match cid {
                "all" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 2l2.4 7.2H22l-6 4.4 2.3 7.2L12 16.4 5.7 20.8 8 13.6 2 9.2h7.6z"/></svg>"#,
                "world" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>"#,
                "tech" | "technology" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="7" y="7" width="10" height="10" rx="2"/><path d="M9 1v3M15 1v3M9 20v3M15 20v3M20 9h3M20 15h3M1 9h3M1 15h3"/></svg>"#,
                "business" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 17l6-6 4 4 8-8"/><path d="M15 7h6v6"/></svg>"#,
                "sports" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M4.6 8.5c4.5 2 10.3 2 14.8 0M4.6 15.5c4.5-2 10.3-2 14.8 0"/></svg>"#,
                "entertainment" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="5" width="18" height="14" rx="2.5"/><polygon points="10,9 16,12 10,15" fill="currentColor" stroke="none"/></svg>"#,
                "science" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 3h6M10 3v6l-5 9a2 2 0 0 0 1.8 3h10.4a2 2 0 0 0 1.8-3l-5-9V3"/></svg>"#,
                _ => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="8"/></svg>"#,
            }
        }
        let mut cat_bar = String::from(r#"<div class="news-cat-strip" role="tablist" aria-label="News categories">"#);
        for (cid, clabel) in crate::news::NEWS_CATEGORIES {
            let active_cls = if data.news_category.eq_ignore_ascii_case(cid) {
                "seg-btn active"
            } else {
                "seg-btn"
            };
            cat_bar.push_str(&format!(
                r#"<button type="button" class="{active_cls}" data-news-cat="{cid}">{}<span>{clabel}</span></button>"#,
                news_category_svg(cid)
            ));
        }
        cat_bar.push_str("</div>");

        // Top Band: Split 50/50 Twin Cinematic Hero Covers (Left Carousel + Right Full-Bleed Cover)
        let hero_count = data.news_items.len().min(4);
        let mut slides_html = String::new();
        let mut dots_html = String::new();
        for (i, (title, url, source, category, published, image_url)) in
            data.news_items.iter().take(hero_count).enumerate()
        {
            let act = if i == 0 { " active" } else { "" };
            let meta = if published.is_empty() {
                html_escape(source)
            } else {
                format!("{} · {}", html_escape(source), html_escape(published))
            };
            let img = if !image_url.trim().is_empty() {
                format!(
                    r#"<img src="{}" alt="" onerror="this.style.display='none';">"#,
                    html_escape(image_url)
                )
            } else {
                String::new()
            };
            slides_html.push_str(&format!(
                r#"<button type="button" class="mg-slide{act}" data-nav="{}">{img}<div class="mg-slide-scrim"><span class="mg-badge" style="align-self:flex-start;">{}</span><p class="mg-slide-title">{}</p><span class="mg-meta">{meta}</span></div></button>"#,
                html_escape(url),
                html_escape(category),
                html_escape(title)
            ));
            dots_html.push_str(&format!(
                r#"<button type="button" class="mg-dot{act}" aria-label="Story {}"></button>"#,
                i + 1
            ));
        }
        let carousel_html = format!(
            r#"<div id="vane-news-carousel" class="mg-carousel" tabindex="0" aria-label="Featured stories">{slides_html}<span class="mg-count">1 / {hero_count}</span><button type="button" class="mg-arrow prev" aria-label="Previous story"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M15 18l-6-6 6-6"/></svg></button><button type="button" class="mg-arrow next" aria-label="Next story"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 18l6-6-6-6"/></svg></button><div class="mg-dots">{dots_html}</div><div class="mg-prog" aria-hidden="true"><div class="mg-prog-fill"></div></div></div>"#
        );

        let top_right = if let Some(second_hero) = data.news_items.get(hero_count) {
            render_cover(second_hero)
        } else {
            String::new()
        };
        let top_band = if top_right.is_empty() {
            format!(r#"<div class="mg-top" style="grid-template-columns:1fr;">{carousel_html}</div>"#)
        } else {
            format!(r#"<div class="mg-top">{carousel_html}{top_right}</div>"#)
        };

        // Rotating Magazine Glass Mosaic Bands
        // Band 0 (Left): 7fr Wide Full-Bleed Cover + 5fr Frosted Quick Briefing (5 items)
        // Band 1 (Center): 4fr Frosted Digest + 4fr Tall Cover + 4fr Dual Spotlights (6 items)
        // Band 2 (Right): 5fr Dual Spotlights + 7fr Wide Full-Bleed Cover (3+ items) or 5fr Briefing + 7fr Cover (5 items)
        let mut cursor = hero_count + if top_right.is_empty() { 0 } else { 1 };
        let total = data.news_items.len();
        let mut bands_html = String::new();
        let mut band_idx = 0usize;
        while cursor < total && band_idx < 6 {
            let rem = total - cursor;
            match band_idx % 3 {
                0 if rem >= 5 => {
                    let slice = &data.news_items[cursor..cursor + 5];
                    let left = render_cover(&slice[0]);
                    let right = render_brief("Quick Briefing", "Live digest", &slice[1..5]);
                    bands_html.push_str(&format!(
                        r#"<div class="mg-band mosaic-left">{left}{right}</div>"#
                    ));
                    cursor += 5;
                }
                1 if rem >= 6 => {
                    let slice = &data.news_items[cursor..cursor + 6];
                    let left = render_brief("Top Reads", "Curated mix", &slice[0..3]);
                    let center = render_cover(&slice[3]);
                    let right = format!(
                        r#"<div class="mg-spot-stack">{}{}</div>"#,
                        render_spot(&slice[4]),
                        render_spot(&slice[5])
                    );
                    bands_html.push_str(&format!(
                        r#"<div class="mg-band mosaic-center">{left}{center}{right}</div>"#
                    ));
                    cursor += 6;
                }
                2 if rem >= 5 => {
                    let slice = &data.news_items[cursor..cursor + 5];
                    let left = render_brief("More Stories", "Latest updates", &slice[0..4]);
                    let right = render_cover(&slice[4]);
                    bands_html.push_str(&format!(
                        r#"<div class="mg-band mosaic-right">{left}{right}</div>"#
                    ));
                    cursor += 5;
                }
                _ if rem >= 3 => {
                    let slice = &data.news_items[cursor..cursor + 3];
                    let spots = format!(
                        r#"<div class="mg-spot-stack">{}{}</div>"#,
                        render_spot(&slice[0]),
                        render_spot(&slice[1])
                    );
                    let feat = render_cover(&slice[2]);
                    if band_idx % 2 == 0 {
                        bands_html.push_str(&format!(
                            r#"<div class="mg-band mosaic-left">{feat}{spots}</div>"#
                        ));
                    } else {
                        bands_html.push_str(&format!(
                            r#"<div class="mg-band mosaic-right">{spots}{feat}</div>"#
                        ));
                    }
                    cursor += 3;
                }
                _ => {
                    let slice = &data.news_items[cursor..total];
                    let spots: String = slice.iter().map(render_spot).collect();
                    bands_html.push_str(&format!(
                        r#"<div class="mg-band mosaic-tail">{spots}</div>"#
                    ));
                    cursor = total;
                }
            }
            band_idx += 1;
        }

        format!(
            r#"{cat_bar}{top_band}<div id="vane-news-grid" class="mg-bands">{bands_html}</div><div id="vane-news-pager" class="news-pager"></div>"#
        )
    };

    let meta_txt = if story_count == 0 {
        region_label.to_string()
    } else {
        format!("{} &middot; {} stories", html_escape(region_label), story_count)
    };
    format!(
        r#"<section class="vane-section" aria-label="Media Insights">
      <div class="news-head-row">
        <div class="news-head-left">
          <h2 class="vane-section-title news-heading">Media Insights</h2>
          <span class="news-sub-meta">{meta_txt}</span>
        </div>
        <div class="news-head-controls">
          {region_select}
          {refresh_btn}
          {mode_seg}
        </div>
      </div>
      <div class="mi-body">{body_cards}</div>
    </section>"#
    )
}

fn build_newtab(data: &InternalPageData) -> (String, String) {
    let wrap_cls = if data.is_private {
        "newtab-wrap is-private"
    } else {
        "newtab-wrap"
    };
    let page_title = if data.is_private {
        "Veil Tab"
    } else {
        "New Tab"
    };
    let heading_html = if data.is_private {
        r##"<div class="veil-badge"><span class="veil-dot"></span><span>Ephemeral Session &middot; Zero History</span></div>
    <div class="brand-stack" style="margin-bottom:18px;">
      <svg width="42" height="42" viewBox="0 0 48 48" fill="none" aria-label="Vane Veil">
        <rect x="3" y="3" width="42" height="42" rx="13" fill="rgba(165,148,249,0.14)" stroke="rgba(165,148,249,0.48)" stroke-width="1.5"/>
        <path d="M24 11l11 4.4v7.9c0 7.1-4.7 12.8-11 14.7-6.3-1.9-11-7.6-11-14.7v-7.9L24 11z" fill="rgba(165,148,249,0.20)" stroke="#A594F9" stroke-width="2" stroke-linejoin="round"/>
        <path d="M18 22.5h12M20 26.5l4 4 4-4" stroke="#F8FAFC" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
      <h1 class="wordmark">Vane Veil</h1>
    </div>
    <p class="private-hero-caption">Ephemeral private session with zero saved history, memory-only cookies, and Vane Shield protection.</p>"##
            .to_string()
    } else {
        // Google Pixel-inspired At a Glance header above the centered wide search bar.
        format!(
            r##"<header class="nt-glance" aria-label="At a Glance">
      <h1 id="vane-glance-date" class="nt-glance-date">Welcome back</h1>
      <div class="nt-glance-sub">
        <span id="vane-glance-greeting">Good day</span>
        <span aria-hidden="true">&middot;</span>
        <span id="vane-glance-time">--:--</span>
        <span aria-hidden="true">&middot;</span>
        <button type="button" class="nt-glance-chip" data-nav="vane://shield">
          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M12 3l7.5 3v5.4c0 4.8-3.2 8.7-7.5 9.8-4.3-1.1-7.5-5-7.5-9.8V6L12 3z" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/></svg>
          <span>vShield &middot; {} blocked</span>
        </button>
      </div>
    </header>"##,
            data.blocked_total
        )
    };
    let placeholder = if data.is_private {
        "Search Google or enter website"
    } else {
        "Search or enter website"
    };

    let mut favs_html = String::new();
    let mut fav_entries: Vec<(String, String)> = if data.show_newtab_pins {
        data.bookmarks.iter().take(12).cloned().collect()
    } else {
        Vec::new()
    };
    if data.is_private
        && !fav_entries
            .iter()
            .any(|(_, u)| u.to_ascii_lowercase().contains("theporndudes.com"))
    {
        fav_entries.push(("ThePornDudes".to_string(), "https://theporndudes.com/".to_string()));
    }
    if !fav_entries.is_empty() && (data.show_newtab_pins || data.is_private) {
        favs_html.push_str(r#"<section class="vane-section" aria-label="Favorites"><h2 class="vane-section-title">Favorites</h2><div class="fav-grid">"#);
        for (title, url) in &fav_entries {
            let short = html_escape(title);
            favs_html.push_str(&format!(
                r#"<button type="button" class="fav-item" data-nav="{}" title="{short}"><span class="fav-squircle">{}</span><span class="fav-label">{short}</span></button>"#,
                html_escape(url),
                favicon_or_emblem_html(title, url),
            ));
        }
        favs_html.push_str("</div></section>");
    }

    let shield_title = if data.is_private {
        "Vane Veil Active"
    } else if data.shield_enabled {
        "Vane Shield Active"
    } else if data.ublock_active {
        "uBlock Origin Lite Active"
    } else {
        "Vane Shield Paused"
    };
    let shield_mode_lbl = match data.shield_default_mode {
        0 => "Off",
        1 => "Basic",
        3 => "Strict",
        _ => "Moderate",
    };
    let shield_desc = if data.is_private {
        format!(
            "No history saved · Memory-only cookies · Vane Shield: {shield_mode_lbl}"
        )
    } else if data.shield_enabled {
        format!(
            "Mode: {shield_mode_lbl} · DNS: {}{}",
            html_escape(&data.dns_provider_label),
            if data.proxy_active { " · Proxy active" } else { "" }
        )
    } else {
        format!(
            "{} blocked · DNS: {}",
            data.blocked_total,
            html_escape(&data.dns_provider_label)
        )
    };
    let privacy_html = if !data.enable_privacy_report && !data.is_private {
        String::new()
    } else {
        let mode_stat = if data.shield_enabled {
            format!("{shield_mode_lbl}")
        } else {
            "Paused".to_string()
        };
        let cookies_status = if data.block_third_party_cookies {
            "Blocked"
        } else {
            "Allowed"
        };
        let domains_html = if data.top_blocked_domains.is_empty() {
            r#"<div class="priv-domain-row"><span style="color:var(--nt-muted);">No trackers intercepted yet in this session.</span><span>0</span></div>"#.to_string()
        } else {
            data.top_blocked_domains
                .iter()
                .take(6)
                .map(|(host, cnt)| {
                    format!(
                        r#"<div class="priv-domain-row"><span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">{}</span><strong style="font-variant-numeric:tabular-nums;">{}</strong></div>"#,
                        html_escape(host),
                        cnt
                    )
                })
                .collect()
        };
        let dash_btns = if data.ublock_active {
            r#"<button type="button" class="glass-pill" data-nav="vane://shield">Shield Dashboard</button><button type="button" class="glass-pill" data-cmd="open_ubol_dashboard">uBOL</button>"#
        } else {
            r#"<button type="button" class="glass-pill" data-nav="vane://shield">Shield Dashboard</button>"#
        };
        let priv_btn = if data.is_private {
            r#"<button type="button" class="glass-pill" data-nav="vane://settings">Settings</button>"#
        } else {
            r#"<button type="button" class="glass-pill" data-cmd="new_private_tab">New Veil</button>"#
        };
        let breakdown = format!(
            "{} ads · {} trackers · {} popups",
            data.shield_ads_blocked, data.shield_trackers_blocked, data.shield_popups_blocked
        );
        format!(
            r##"<section class="vane-section" aria-label="Privacy Report">
      <h2 class="vane-section-title">Privacy Report</h2>
      <div class="privacy-card">
        <div class="priv-top">
          <div class="privacy-left">
            <span class="privacy-icon">
              <svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">
                <path d="M12 3l7.5 3v5.4c0 4.8-3.2 8.7-7.5 9.8-4.3-1.1-7.5-5-7.5-9.8V6L12 3z" stroke="currentColor" stroke-width="2" stroke-linejoin="round"/>
                <path d="M8.8 12.2l2.1 2.2 4.3-4.6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
              </svg>
            </span>
            <div>
              <p class="privacy-title">{shield_title}</p>
              <p class="privacy-sub">{shield_desc}</p>
            </div>
          </div>
          <div class="privacy-meta">
            {dash_btns}
            {priv_btn}
          </div>
        </div>
        <div class="priv-stats">
          <div class="priv-stat"><div class="priv-stat-num">{}</div><div class="priv-stat-lbl">{breakdown}</div></div>
          <div class="priv-stat"><div class="priv-stat-num">{mode_stat}</div><div class="priv-stat-lbl">Protection Mode</div></div>
          <div class="priv-stat"><div class="priv-stat-num">{}</div><div class="priv-stat-lbl">Encrypted DNS (DoH)</div></div>
          <div class="priv-stat"><div class="priv-stat-num">{cookies_status}</div><div class="priv-stat-lbl">3rd-party cookies</div></div>
        </div>
        <details class="priv-details">
          <summary>Top blocked tracker domains ({})</summary>
          <div class="priv-domains">{domains_html}</div>
        </details>
      </div>
    </section>"##,
            data.blocked_total,
            html_escape(&data.dns_provider_label),
            data.top_blocked_domains.len()
        )
    };


    let insights_html = build_media_insights_html(data);

    let mut recent_html = String::new();
    if !data.is_private && data.show_newtab_recent && !data.history.is_empty() {
        recent_html.push_str(r#"<section class="vane-section" aria-label="Recently Visited"><h2 class="vane-section-title">Recently Visited</h2><div class="recent-list">"#);
        let mut seen = std::collections::HashSet::new();
        let mut count = 0usize;
        for (title, url, _) in &data.history {
            let host = host_label(url);
            if !seen.insert(host.clone()) {
                continue;
            }
            recent_html.push_str(&format!(
                r#"<button type="button" class="recent-row" data-nav="{}"><span class="recent-card-icon">{}</span><span class="recent-card-meta"><span class="recent-card-title">{}</span></span><span class="recent-card-host">{}</span></button>"#,
                html_escape(url),
                favicon_or_emblem_html(title, url),
                html_escape(title),
                html_escape(&host),
            ));
            count += 1;
            if count >= 4 {
                break;
            }
        }
        recent_html.push_str("</div></section>");
    }

    let has_wp = !data.is_private && !data.newtab_wallpaper_css.trim().is_empty();
    let card_cls = match data.newtab_card_style.as_str() {
        "translucent" => "card-translucent",
        "opaque" => "card-opaque",
        _ => "card-glass",
    };
    let wrap_extra_cls = if has_wp {
        format!("{wrap_cls} has-wp {card_cls}")
    } else {
        format!("{wrap_cls} {card_cls}")
    };
    let wrap_style = if has_wp {
        format!(r#" style="background:{};""#, data.newtab_wallpaper_css)
    } else {
        String::new()
    };

    let customize_html = if data.is_private {
        String::new()
    } else {
        let pin_btn = if data.show_newtab_pins { "Shown" } else { "Hidden" };
        let rec_btn = if data.show_newtab_recent { "Shown" } else { "Hidden" };
        let mo = if data.news_feed_mode_id == "off" { "active" } else { "" };
        let mp = if data.news_feed_mode_id == "partial" { "active" } else { "" };
        let mf = if data.news_feed_mode_id == "full" { "active" } else { "" };
        let cs_glass = if data.newtab_card_style != "translucent" && data.newtab_card_style != "opaque" { "active" } else { "" };
        let cs_trans = if data.newtab_card_style == "translucent" { "active" } else { "" };
        let cs_opaq = if data.newtab_card_style == "opaque" { "active" } else { "" };
        let wp_id = data.newtab_wallpaper_id.as_str();
        let none_active = if wp_id.is_empty() || wp_id == "none" { " active" } else { "" };
        let auto_off = if data.wallpaper_auto_switch == "off" { "active" } else { "" };
        let auto_tab = if data.wallpaper_auto_switch == "every_tab" { "active" } else { "" };
        let auto_day = if data.wallpaper_auto_switch == "daily" { "active" } else { "" };
        let mut photo_grid = format!(
            r#"<button type="button" class="wp-none-btn{none_active}" data-cmd="wallpaper:none">None</button>"#,
        );
        for (pid, ptitle, purl) in data.wallpaper_photos.iter().take(11) {
            let active_cls = if wp_id == purl || wp_id == pid { " active" } else { "" };
            photo_grid.push_str(&format!(
                r#"<button type="button" class="wp-photo-btn{active_cls}" title="{}" data-cmd="wallpaper:url:{}"><img src="{}" alt="{}" loading="lazy"></button>"#,
                html_escape(ptitle),
                html_escape(purl),
                html_escape(purl),
                html_escape(ptitle),
            ));
        }
        format!(
            r##"<button type="button" id="customize-toggle" class="customize-btn" title="Customize Start Page" aria-label="Customize Start Page">
  <svg width="16" height="16" viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="9" cy="7" r="2.2" fill="currentColor"/><circle cx="15" cy="12" r="2.2" fill="currentColor"/><circle cx="11" cy="17" r="2.2" fill="currentColor"/></svg>
</button>
<div id="customize-popover" class="customize-pop" role="dialog" aria-label="Customize Start Page">
  <div class="cust-head">
    <span class="cust-title">Customize</span>
    <button type="button" id="customize-close" class="cust-close" aria-label="Close Customize">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
    </button>
  </div>
  <div class="cust-row"><span>Favorites</span><button type="button" class="btn-ghost" data-cmd="newtab_pins_toggle">{pin_btn}</button></div>
  <div class="cust-row"><span>Recently Visited</span><button type="button" class="btn-ghost" data-cmd="newtab_recent_toggle">{rec_btn}</button></div>
  <div class="cust-group">
    <span class="cust-group-lbl">Media Insights</span>
    <div class="sf-seg">
      <button type="button" class="{mo}" data-cmd="news_mode:off">Off</button>
      <button type="button" class="{mp}" data-cmd="news_mode:partial">Partial</button>
      <button type="button" class="{mf}" data-cmd="news_mode:full">Full</button>
    </div>
    <span class="cust-sub-lbl">Card Surface</span>
    <div class="sf-seg">
      <button type="button" class="{cs_glass}" data-cmd="newtab_card_style:glass">Glass</button>
      <button type="button" class="{cs_trans}" data-cmd="newtab_card_style:translucent">Translucent</button>
      <button type="button" class="{cs_opaq}" data-cmd="newtab_card_style:opaque">Opaque</button>
    </div>
  </div>
  <div class="cust-group" style="padding-bottom:2px;">
    <span class="cust-group-lbl">Wallpaper Photos</span>
    <div class="wp-grid">{photo_grid}</div>
    <span class="cust-sub-lbl">Auto-switch wallpaper</span>
    <div class="sf-seg">
      <button type="button" class="{auto_off}" data-cmd="wallpaper_auto:off">Off</button>
      <button type="button" class="{auto_tab}" data-cmd="wallpaper_auto:every_tab">Every Tab</button>
      <button type="button" class="{auto_day}" data-cmd="wallpaper_auto:daily">Daily</button>
    </div>
    <div class="controls-row" style="width:100%;margin-top:2px;">
      <button type="button" class="btn-ghost" style="flex:1;" data-cmd="wallpaper_refresh">New Photos</button>
      <button type="button" class="btn-ghost" style="flex:1;" data-cmd="wallpaper_pick">Upload...</button>
    </div>
  </div>
</div>"##,
        )
    };

    let body = format!(
        r##"<main class="{wrap_extra_cls}"{wrap_style}>
  <div class="newtab-inner">
    {heading_html}
    <div class="nt-search-wrap">
      <form id="vane-search-form" class="search-form" autocomplete="off">
        <span class="search-glass-icon" aria-hidden="true">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none">
            <circle cx="11" cy="11" r="7" stroke="currentColor" stroke-width="2"/>
            <path d="M16.5 16.5L21 21" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
          </svg>
        </span>
        <input id="vane-search-input" class="search-input" type="text" placeholder="{placeholder}" aria-label="{placeholder}">
        <button type="submit" class="vane-go" aria-label="Search">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
            <path d="M5 12h14m-6-6l6 6-6 6" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
        </button>
      </form>
      <div id="vane-nt-dropdown" class="nt-dropdown" role="listbox"></div>
    </div>
    {favs_html}
    {privacy_html}
  </div>
  <div class="newtab-wide">
    <div id="vane-media-insights-host">{insights_html}</div>
  </div>
  <div class="newtab-inner" style="padding-top:0;">
    {recent_html}
  </div>
  <footer class="quiet-footer">
    <button type="button" class="quiet-link" data-nav="vane://shield">Shield</button>
    <button type="button" class="quiet-link" data-nav="vane://history">History</button>
    <button type="button" class="quiet-link" data-nav="vane://downloads">Downloads</button>
    <button type="button" class="quiet-link" data-nav="vane://pdf">PDF Studio</button>
    <button type="button" class="quiet-link" data-nav="vane://vault">Vault</button>
    <button type="button" class="quiet-link" data-nav="vane://extensions">Extensions</button>
    <button type="button" class="quiet-link" data-nav="vane://inspector">DevTools</button>
    <button type="button" class="quiet-link" data-nav="vane://settings">Settings</button>
  </footer>
  {customize_html}
</main>"##
    );
    (page_title.to_string(), page_shell(page_title, data, &body))
}

fn format_size_label(bytes: u64) -> String {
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

fn file_type_svg(filename: &str) -> &'static str {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "zip" | "rar" | "7z" | "tar" | "gz" => {
            r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none"><rect x="4" y="4" width="16" height="16" rx="3" stroke="currentColor" stroke-width="1.9"/><path d="M12 4v16M9.5 8h5M9.5 12h5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>"#
        }
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" => {
            r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none"><rect x="3.5" y="5" width="17" height="14" rx="2.5" stroke="currentColor" stroke-width="1.9"/><circle cx="9" cy="10" r="1.5" fill="currentColor"/><path d="M4.5 17l5-4.5 4 3.5 3-2.5 3 3.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
        }
        "mp4" | "mkv" | "webm" | "mov" | "mp3" | "wav" | "flac" => {
            r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none"><rect x="3.5" y="5" width="17" height="14" rx="3" stroke="currentColor" stroke-width="1.9"/><polygon points="10,9 16,12 10,15" fill="currentColor"/></svg>"#
        }
        "pdf" | "doc" | "docx" | "txt" | "md" => {
            r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none"><path d="M6 3.5h8.5L19 8v12.5a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-16a1 1 0 0 1 1-1z" stroke="currentColor" stroke-width="1.9" stroke-linejoin="round"/><path d="M9 12h6M9 16h4" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg>"#
        }
        _ => {
            r#"<svg width="18" height="18" viewBox="0 0 24 24" fill="none"><path d="M12 4v10m0 0l-4-4m4 4l4-4M5 18h14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"/></svg>"#
        }
    }
}

fn build_history(data: &InternalPageData) -> (String, String) {
    let mut raw_rows = String::new();
    for (title, url, ts) in &data.history {
        let host = host_label(url);
        let hay = html_escape(&format!(
            "{} {} {}",
            title.to_lowercase(),
            url.to_lowercase(),
            host.to_lowercase()
        ));
        let e_url = html_escape(url);
        let e_title = html_escape(title);
        let e_host = html_escape(&host);
        let key = html_escape(&format!("{ts}:{url}"));
        let del_cmd = html_escape(&format!("delete_history:{ts}:{url}"));
        let icon = favicon_or_emblem_html(title, url);
        raw_rows.push_str(&format!(
            r##"<div class="h-row" data-key="{key}" data-ts="{ts}" data-hay="{hay}" data-nav="{e_url}">
  <span class="h-icon">{icon}</span>
  <div class="h-meta">
    <p class="h-title">{e_title}</p>
    <p class="h-sub">{e_host} &middot; {e_url}</p>
  </div>
  <span class="h-time"></span>
  <div class="h-actions">
    <button type="button" class="icon-act" data-open-new="{e_url}" title="Open in New Tab" aria-label="Open in New Tab">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none"><path d="M14 5h5v5M10 14L19 5M19 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2h4" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>
    </button>
    <button type="button" class="icon-act danger" data-del-hist="{del_cmd}" title="Remove from History" aria-label="Remove from History">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
    </button>
  </div>
</div>"##
        ));
    }

    let content_html = if data.history.is_empty() {
        r#"<div class="empty">No browsing history yet. Sites you visit will appear here grouped by date.</div>"#
            .to_string()
    } else {
        format!(
            r#"<div id="history-raw" style="display:none;">{raw_rows}</div>
<div id="history-groups"></div>
<div id="history-empty-filtered" class="empty" style="display:none;">No visits match your current filter.</div>"#
        )
    };

    let clear_btn = if data.history.is_empty() {
        String::new()
    } else {
        r#"<button type="button" id="clear-hist-open" class="btn-ghost">Clear History</button>"#
            .to_string()
    };

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">History</h1>
        <p class="page-sub">{} recent visit(s)</p>
      </div>
    </div>
    {clear_btn}
  </div>
  {}
  <div id="clear-hist-confirm" class="confirm-bar" role="alertdialog" aria-label="Confirm clear history">
    <span style="font-size:13px;font-weight:500;">Clear all browsing history from this profile?</span>
    <div class="controls-row">
      <button type="button" id="clear-hist-cancel" class="btn-ghost">Cancel</button>
      <button type="button" class="btn-danger" data-cmd="clear_history">Clear All</button>
    </div>
  </div>
  <div class="inline-form" style="margin-bottom:12px;">
    <input id="history-filter" class="text-input" type="search" placeholder="Search history by title or site..." aria-label="Search history">
  </div>
  <div class="seg-row" role="tablist" aria-label="Filter by date">
    <button type="button" class="seg-btn active" data-hist-range="all">All</button>
    <button type="button" class="seg-btn" data-hist-range="today">Today</button>
    <button type="button" class="seg-btn" data-hist-range="yesterday">Yesterday</button>
    <button type="button" class="seg-btn" data-hist-range="week">Last 7 Days</button>
    <button type="button" class="seg-btn" data-hist-range="older">Older</button>
  </div>
  {content_html}
</main>"#,
        vane_logo_svg(34),
        data.history.len(),
        page_nav("vane://history")
    );
    ("History".to_string(), page_shell("History", data, &body))
}

fn build_downloads(data: &InternalPageData) -> (String, String) {
    let mut rows_html = String::new();
    if data.downloads.is_empty() {
        rows_html.push_str(
            r#"<div class="empty">No downloads yet. Files you save in Vane appear here grouped by date with live progress, copy-link, and quick open actions.</div>"#,
        );
    } else {
        for (id, filename, url, path, status, ts, size_bytes) in &data.downloads {
            let st_key = match status.as_str() {
                "Completed" => "completed",
                "Failed" => "failed",
                _ => "inprogress",
            };
            let is_done = st_key == "completed";
            let is_prog = st_key == "inprogress";
            let exists = !is_done || path.is_empty() || std::path::Path::new(path).exists();
            let hay = html_escape(&format!(
                "{} {} {}",
                filename.to_lowercase(),
                url.to_lowercase(),
                path.to_lowercase()
            ));
            let (recv_b, tot_b) = data
                .download_progress
                .get(id)
                .copied()
                .unwrap_or((0, *size_bytes));
            let display_size = if is_prog && recv_b > 0 {
                if tot_b > 0 {
                    format!("{} / {}", format_size_label(recv_b), format_size_label(tot_b))
                } else {
                    format!("{} downloaded", format_size_label(recv_b))
                }
            } else {
                format_size_label(*size_bytes)
            };
            let src_host = html_escape(url.split('/').take(3).collect::<Vec<_>>().join("/").trim_end_matches('/'));
            let title_html = if is_done && !exists {
                format!(
                    r#"<p class="h-title"><span class="dl-deleted">{}</span><span class="dl-deleted-pill">Deleted</span></p>"#,
                    html_escape(filename)
                )
            } else if is_done && !path.is_empty() {
                format!(
                    r#"<p class="h-title"><button type="button" class="ext-link-btn" style="font-size:13.6px;font-weight:600;padding:0;" data-cmd="dl_open:{id}">{}</button></p>"#,
                    html_escape(filename)
                )
            } else {
                format!(r#"<p class="h-title">{}</p>"#, html_escape(filename))
            };
            let mut sub_parts = vec![format!("From {src_host}")];
            if !display_size.is_empty() {
                sub_parts.push(html_escape(&display_size));
            }
            if st_key == "failed" {
                sub_parts.push("<span style=\"color:#dc2626;\">Failed</span>".to_string());
            }
            let prog_bar = if is_prog {
                let pct = if tot_b > 0 {
                    ((recv_b as f32 / tot_b as f32) * 100.0).clamp(6.0, 99.0)
                } else {
                    38.0
                };
                format!(r#"<div class="dl-prog-track"><div class="dl-prog-fill" style="width:{pct:.1}%;"></div></div>"#)
            } else {
                String::new()
            };
            let reveal_btn = if !path.is_empty() && exists {
                format!(
                    r#"<button type="button" class="icon-act" data-cmd="dl_reveal:{id}" title="Show in folder" aria-label="Show in folder"><svg width="15" height="15" viewBox="0 0 24 24" fill="none"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7z" stroke="currentColor" stroke-width="1.8"/></svg></button>"#
                )
            } else {
                String::new()
            };
            let copy_btn = if !url.is_empty() {
                format!(
                    r#"<button type="button" class="icon-act" data-cmd="copy_text:{}" title="Copy download link" aria-label="Copy download link"><svg width="15" height="15" viewBox="0 0 24 24" fill="none"><path d="M10 13a5 5 0 0 0 7.07 0l2.83-2.83a5 5 0 0 0-7.07-7.07L11 4.93M14 11a5 5 0 0 0-7.07 0L4.1 13.83a5 5 0 0 0 7.07 7.07L13 19.07" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/></svg></button>"#,
                    html_escape(url)
                )
            } else {
                String::new()
            };
            rows_html.push_str(&format!(
                r##"<div class="dl-row" data-dl-row="1" data-status="{st_key}" data-ts="{ts}" data-hay="{hay}">
  <span class="dl-icon">{}</span>
  <div class="dl-meta">
    {title_html}
    <p class="h-sub">{} &middot; <span class="dl-time"></span></p>
    {prog_bar}
  </div>
  <div class="dl-actions">
    {copy_btn}
    {reveal_btn}
    <button type="button" class="icon-act danger" data-cmd="dl_remove:{id}" title="Remove from list" aria-label="Remove download">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
    </button>
  </div>
</div>"##,
                file_type_svg(filename),
                sub_parts.join(" &middot; ")
            ));
        }
    }

    let clear_btn = if data.downloads.is_empty() {
        String::new()
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="clear_downloads">Clear all</button>"#
            .to_string()
    };
    let folder_note = if data.download_dir.is_empty() {
        "System Downloads folder"
    } else {
        data.download_dir.as_str()
    };

    let ask_btn = if data.ask_download_location {
        r#"<button type="button" class="btn-ghost active" data-cmd="ask_dl_toggle">Ask: On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="ask_dl_toggle">Ask: Off</button>"#
    };

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Download history</h1>
        <p class="page-sub">{} item(s) &middot; Saving to {}</p>
      </div>
    </div>
    <div style="flex:1;display:flex;justify-content:center;padding:0 12px;">
      <input id="history-filter" class="text-input dl-search-pill" type="search" placeholder="Search download history" aria-label="Search download history">
    </div>
    <div class="controls-row">
      {ask_btn}
      <button type="button" class="btn-ghost" data-cmd="dl_open_folder">Open Folder</button>
      {clear_btn}
    </div>
  </div>
  {}
  <div class="seg-row" role="tablist" aria-label="Filter by status">
    <button type="button" class="seg-btn active" data-dl-filter="all">All</button>
    <button type="button" class="seg-btn" data-dl-filter="completed">Completed</button>
    <button type="button" class="seg-btn" data-dl-filter="inprogress">Downloading</button>
    <button type="button" class="seg-btn" data-dl-filter="failed">Failed</button>
  </div>
  <div id="dl-groups">{rows_html}</div>
</main>"#,
        vane_logo_svg(34),
        data.downloads.len(),
        html_escape(folder_note),
        page_nav("vane://downloads")
    );
    ("Downloads".to_string(), page_shell("Downloads", data, &body))
}

fn build_extensions(data: &InternalPageData) -> (String, String) {
    let dev_mode = data.ext_developer_mode;
    let pin_new = data.ext_pin_new_to_toolbar;
    let mut cards_html = String::new();
    if data.extensions.is_empty() {
        cards_html.push_str(
            r#"<div class="empty" style="grid-column:1 / -1;">No extensions installed yet. Open Web Store Catalog or click Install URL / ID above to add Chrome extensions directly into Vane.</div>"#,
        );
    } else {
        for ext in &data.extensions {
            let icon_inner = if !ext.icon_data_uri.is_empty() {
                format!(r#"<img src="{}" alt="">"#, html_escape(&ext.icon_data_uri))
            } else {
                let ch = ext.name.chars().next().unwrap_or('E').to_ascii_uppercase();
                html_escape(&ch.to_string())
            };
            let desc = if ext.description.trim().is_empty() {
                "Chrome-compatible browser extension running in Vane."
            } else {
                ext.description.trim()
            };
            let display_id = if !ext.cws_id.is_empty() {
                ext.cws_id.as_str()
            } else {
                ext.id.as_str()
            };
            let is_ubol = ext.id.to_ascii_lowercase().contains("ublock")
                || ext.name.to_ascii_lowercase().contains("ublock");
            let dev_meta = if dev_mode {
                let sw_line = if ext.has_service_worker {
                    format!(
                        r#"<span>Inspect views: <button type="button" class="ext-link-btn" data-cmd="devtools">service worker ({})</button></span>"#,
                        if ext.enabled { "Active" } else { "Inactive" }
                    )
                } else {
                    String::new()
                };
                let dash_link = if is_ubol {
                    r#"<button type="button" class="ext-link-btn" data-cmd="open_ubol_dashboard">Dashboard &#8599;</button><button type="button" class="ext-link-btn" data-cmd="adblock_install_update">Update uBOL</button>"#
                } else {
                    ""
                };
                let upd_link = format!(
                    r#"<button type="button" class="ext-link-btn" data-cmd="ext_update:{}">Update</button>"#,
                    html_escape(&ext.id)
                );
                format!(
                    r#"<div class="ext-dev-meta"><span>ID: {}</span>{sw_line}<div class="ext-meta-links">{dash_link}{upd_link}</div></div>"#,
                    html_escape(display_id)
                )
            } else if is_ubol {
                r#"<div class="ext-dev-meta"><div class="ext-meta-links"><button type="button" class="ext-link-btn" data-cmd="open_ubol_dashboard">Dashboard &#8599;</button><button type="button" class="ext-link-btn" data-cmd="adblock_install_update">Update uBOL</button></div></div>"#.to_string()
            } else {
                String::new()
            };
            let card_cls = if ext.enabled { "ext-card" } else { "ext-card disabled" };
            let sw_cls = if ext.enabled { "vane-sw on" } else { "vane-sw" };
            let pin_cls = if ext.pinned { "ext-pin-btn active" } else { "ext-pin-btn" };
            let pin_title = if ext.pinned { "Unpin from Plugins menu" } else { "Pin to Plugins menu" };
            let search_hay = html_escape(&format!("{} {} {} {}", ext.name, desc, display_id, ext.id));
            cards_html.push_str(&format!(
                r#"<article class="{card_cls}" data-search="{search_hay}">
  <div class="ext-card-top">
    <span class="ext-icon">{icon_inner}</span>
    <div class="ext-card-info">
      <div class="ext-card-head">
        <h3 class="ext-card-name">{}</h3>
        <span class="ext-card-ver">{}</span>
        <span class="ext-risk-badge ext-risk-{}" title="{}">{}</span>
      </div>
      <p class="ext-card-desc">{}</p>
      {dev_meta}
    </div>
  </div>
  <div class="ext-card-foot">
    <div class="controls-row" style="gap:7px;">
      <button type="button" class="ext-pill-btn" data-ext-details="1" data-id="{}" data-cws-id="{}" data-name="{}" data-ver="{}" data-mv="{}" data-desc="{}" data-path="{}" data-perms="{}" data-hosts="{}" data-icon="{}" data-enabled="{}" data-pinned="{}" data-dash="{}">Details</button>
      <button type="button" class="ext-pill-btn danger" data-cmd="ext_remove:{}">Remove</button>
    </div>
    <div class="controls-row" style="gap:8px;">
      <button type="button" class="{pin_cls}" data-cmd="ext_pin:{}" title="{pin_title}" aria-label="{pin_title}">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="{}" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M12 17v5M9 4h6l-1 6 3 3H7l3-3-1-6z"/></svg>
      </button>
      <button type="button" class="{sw_cls}" data-cmd="ext_toggle:{}" aria-label="Toggle {}" title="{}"></button>
    </div>
  </div>
</article>"#,
                html_escape(&ext.name),
                html_escape(&ext.version),
                html_escape(&ext.risk_level),
                html_escape(&ext.risk_summary),
                html_escape(match ext.risk_level.as_str() {
                    "high" => "High Access",
                    "moderate" => "Moderate",
                    _ => "Low Access",
                }),
                html_escape(desc),
                html_escape(&ext.id),
                html_escape(display_id),
                html_escape(&ext.name),
                html_escape(&ext.version),
                html_escape(&ext.mv_label),
                html_escape(desc),
                html_escape(&ext.folder_path),
                html_escape(&ext.permissions),
                html_escape(&ext.patterns),
                html_escape(&ext.icon_data_uri),
                if ext.enabled { "1" } else { "0" },
                if ext.pinned { "1" } else { "0" },
                if is_ubol || ext.has_dashboard { "1" } else { "0" },
                html_escape(&ext.id),
                html_escape(&ext.id),
                if ext.pinned { "currentColor" } else { "none" },
                html_escape(&ext.id),
                html_escape(&ext.name),
                if ext.enabled { "Disable extension" } else { "Enable extension" },
            ));
        }
    }

    let mut catalog_html = String::from(r#"<div class="cws-grid">"#);
    for feat in crate::cws::CWS_FEATURED_EXTENSIONS {
        let installed = data.extensions.iter().any(|ext| {
            ext.id.eq_ignore_ascii_case(feat.folder_name)
                || ext.id.eq_ignore_ascii_case(feat.id)
                || ext.cws_id.eq_ignore_ascii_case(feat.id)
                || ext.name.eq_ignore_ascii_case(feat.name)
        });
        let official_badge = if feat.is_official {
            r#"<span class="badge on">Official</span>"#
        } else {
            r#"<span class="badge">Store</span>"#
        };
        let btn_lbl = if installed { "Update" } else { "Install" };
        let cat_hay = html_escape(&format!("{} {} {}", feat.name, feat.summary, feat.category));
        catalog_html.push_str(&format!(
            r#"<div class="cws-card" data-search="{cat_hay}"><div><div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:6px;"><strong style="font-size:13.5px;">{}</strong>{official_badge}</div><p class="row-sub" style="margin:0;">{}</p></div><div style="display:flex;justify-content:space-between;align-items:center;gap:8px;"><span style="font-size:11px;color:var(--muted);">{}</span><button type="button" class="btn-primary" data-cmd="cws_install:{}">{btn_lbl}</button></div></div>"#,
            html_escape(feat.name),
            html_escape(feat.summary),
            html_escape(feat.category),
            feat.id
        ));
    }
    catalog_html.push_str("</div>");

    let prog_open = if !data.ext_progress_state.is_empty() { " open" } else { "" };
    let prog_state = if data.ext_progress_state.is_empty() { "idle" } else { data.ext_progress_state.as_str() };
    let prog_pct = data.ext_progress_pct.min(100);
    let prog_pct_label = if prog_state == "done" {
        "Done".to_string()
    } else if prog_state == "error" {
        "Error".to_string()
    } else {
        format!("{prog_pct}%")
    };
    let prog_fill_bg = if prog_state == "error" {
        "var(--err)"
    } else if prog_state == "done" {
        "rgb(22,163,74)"
    } else {
        "var(--accent)"
    };
    let prog_msg = if data.ext_progress_msg.is_empty() {
        "Ready".to_string()
    } else {
        html_escape(&data.ext_progress_msg)
    };
    let dev_sw_cls = if dev_mode { "vane-sw on" } else { "vane-sw" };
    let pin_new_sw_cls = if pin_new { "vane-sw on" } else { "vane-sw" };
    let restart_banner_html = if data.cef_extensions_restart_needed {
        r#"<div class="ext-restart-banner"><span><strong>Restart required:</strong> Chrome extensions loaded by vEngine 158 OSR apply on next browser launch.</span><span class="badge off">Pending restart</span></div>"#
    } else {
        ""
    };
    let devbar_html = if dev_mode {
        r#"<div class="ext-devbar">
  <button type="button" class="ext-pill-btn" data-cmd="ext_load_unpacked">Load unpacked</button>
  <button type="button" class="ext-pill-btn" id="btn-ext-install-drawer">Install URL / ID</button>
  <button type="button" class="ext-pill-btn" id="btn-check-ext-upd" data-cmd="ext_check_updates">Update</button>
  <button type="button" class="ext-pill-btn" data-cmd="ext_reload_tabs">Reload tabs</button>
  <button type="button" class="ext-pill-btn" data-cmd="ext_rescan">Rescan</button>
</div>"#
    } else {
        ""
    };

    let body = format!(
        r#"<div class="ext-shell">
  <header class="ext-topbar">
    <div class="ext-brand">
      {}
      <span>Extensions</span>
    </div>
    <div class="ext-search-wrap">
      <svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>
      <input id="vane-ext-search" class="ext-search" type="search" placeholder="Search extensions" aria-label="Search extensions">
    </div>
    <label class="ext-sw-label">
      <span>Developer mode</span>
      <button type="button" class="{dev_sw_cls}" data-cmd="ext_dev_mode_toggle" aria-label="Toggle Developer mode"></button>
    </label>
  </header>
  {devbar_html}
  <div class="ext-body">
    <aside class="ext-rail" aria-label="Extensions navigation">
      <button type="button" class="ext-nav-btn active" data-ext-view="installed">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round"><path d="M14 3a2 2 0 0 1 2 2v2h3a2 2 0 0 1 2 2v3h-2a2 2 0 0 0 0 4h2v3a2 2 0 0 1-2 2h-3v-2a2 2 0 0 0-4 0v2H5a2 2 0 0 1-2-2v-3h2a2 2 0 0 0 0-4H3V9a2 2 0 0 1 2-2h3V5a2 2 0 0 1 2-2h4z"/></svg>
        <span>My extensions</span>
      </button>
      <button type="button" class="ext-nav-btn" data-ext-view="catalog">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M3 9h18M9 14h6"/></svg>
        <span>Web Store Catalog</span>
      </button>
      <button type="button" class="ext-nav-btn" data-ext-view="shortcuts">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="5" width="20" height="14" rx="2.5"/><path d="M6 9h2M10 9h2M14 9h2M18 9h0M6 13h2M10 13h4M16 13h2"/></svg>
        <span>Keyboard shortcuts</span>
      </button>
      <div class="ext-rail-sep"></div>
      <div class="ext-store-callout">
        Unpacked MV2/MV3 Chrome extensions run natively inside vEngine 158 OSR via <code>--load-extension</code>.
        <br>
        <button type="button" data-cmd="open_url:https://chromewebstore.google.com/">Chrome Web Store &#8599;</button>
      </div>
      <div class="ext-rail-sep"></div>
      <div style="display:flex;flex-wrap:wrap;gap:6px;padding:0 4px;">
        <button type="button" class="ext-pill-btn" style="height:28px;font-size:11.6px;" data-nav="vane://newtab">New Tab</button>
        <button type="button" class="ext-pill-btn" style="height:28px;font-size:11.6px;" data-nav="vane://settings">Settings</button>
      </div>
    </aside>
    <main class="ext-main">
      {restart_banner_html}
      <div id="vane-ext-progress" class="ext-prog-card{prog_open}" data-state="{prog_state}" role="status" aria-live="polite">
        <div class="ext-prog-head">
          <span id="vane-ext-prog-msg">{prog_msg}</span>
          <div style="display:flex;align-items:center;gap:8px;">
            <span id="vane-ext-prog-pct" style="font-size:11.5px;color:var(--muted);">{prog_pct_label}</span>
            <button type="button" id="vane-ext-prog-close" class="btn-ghost" style="padding:2px 8px;font-size:11px;">×</button>
          </div>
        </div>
        <div class="ext-prog-track"><div id="vane-ext-prog-fill" class="ext-prog-fill" style="width:{prog_pct}%;background:{prog_fill_bg};"></div></div>
      </div>
      <div id="vane-cws-drawer" class="ext-drawer">
        <p class="row-sub" style="margin:0 0 8px;">Paste any Chrome Web Store URL or 32-character extension ID to download, unpack, and enable it inside Vane.</p>
        <form id="vane-cws-form" class="inline-form">
          <input id="vane-cws-input" class="text-input" type="text" placeholder="https://chromewebstore.google.com/detail/... or extension ID" aria-label="Chrome Web Store URL or ID">
          <button type="submit" class="ext-pill-btn solid">Install</button>
        </form>
      </div>
      <section id="ext-view-installed" class="ext-view-pane active">
        <div class="ext-section-head">
          <h2 class="ext-section-title">All Extensions ({})</h2>
          <label class="ext-sw-label" style="font-size:12.4px;color:var(--muted);">
            <span>Pin new extensions to Toolbar</span>
            <button type="button" class="{pin_new_sw_cls}" data-cmd="ext_pin_new_toggle" aria-label="Pin new extensions to Toolbar"></button>
          </label>
        </div>
        <div class="ext-grid">{cards_html}</div>
      </section>
      <section id="ext-view-catalog" class="ext-view-pane">
        <div class="ext-section-head">
          <h2 class="ext-section-title">Popular Chrome Web Store Catalog</h2>
          <button type="button" class="ext-pill-btn" data-cmd="open_url:https://chromewebstore.google.com/">Open Web Store &#8599;</button>
        </div>
        {catalog_html}
      </section>
      <section id="ext-view-shortcuts" class="ext-view-pane">
        <div class="ext-section-head">
          <h2 class="ext-section-title">Keyboard Shortcuts</h2>
        </div>
        <div class="sf-card">
          <div class="sf-row"><div><p class="row-title">Open Plugins menu</p><p class="row-sub">Quick toggle, search, pin &amp; check updates</p></div><span class="badge">Ctrl+Shift+E</span></div>
          <div class="sf-row"><div><p class="row-title">Vane Command search</p><p class="row-sub">Universal search, math &amp; currency conversions</p></div><span class="badge">Ctrl+Space</span></div>
          <div class="sf-row"><div><p class="row-title">Inspect / DevTools</p><p class="row-sub">Docked CDP Elements, Console &amp; Network</p></div><span class="badge">F12</span></div>
          <div class="sf-row"><div><p class="row-title">Picture-in-Picture</p><p class="row-sub">Pop active video into floating window</p></div><span class="badge">Alt+P</span></div>
        </div>
      </section>
    </main>
  </div>
  <div id="vane-ext-details-modal" class="ext-modal-back" role="dialog" aria-modal="true" aria-label="Extension details">
    <div class="ext-modal">
      <div style="display:flex;align-items:center;gap:14px;margin-bottom:14px;">
        <span id="ext-m-icon" class="ext-icon" style="width:46px;height:46px;">E</span>
        <div style="flex:1;min-width:0;">
          <h3 id="ext-m-name" style="margin:0;font-size:17px;font-weight:700;">Extension</h3>
          <p id="ext-m-ver" style="margin:2px 0 0;font-size:12px;color:var(--muted);">Version 1.0</p>
        </div>
        <button type="button" id="ext-m-close" class="ext-pill-btn" style="padding:0 11px;">×</button>
      </div>
      <p id="ext-m-desc" style="margin:0 0 12px;font-size:13px;line-height:1.45;color:var(--ink);"></p>
      <div class="ext-detail-row"><span class="ext-detail-lbl">Extension ID</span><span id="ext-m-id" class="ext-detail-val"></span></div>
      <div class="ext-detail-row"><span class="ext-detail-lbl">Manifest</span><span id="ext-m-mv" class="ext-detail-val"></span></div>
      <div class="ext-detail-row"><span class="ext-detail-lbl">Permissions</span><span id="ext-m-perms" class="ext-detail-val"></span></div>
      <div class="ext-detail-row"><span class="ext-detail-lbl">Host matches</span><span id="ext-m-hosts" class="ext-detail-val"></span></div>
      <div class="ext-detail-row"><span class="ext-detail-lbl">Folder</span><span id="ext-m-path" class="ext-detail-val" style="font-size:11.5px;color:var(--muted);"></span></div>
      <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;flex-wrap:wrap;margin-top:16px;">
        <div class="controls-row" style="gap:7px;">
          <button type="button" id="ext-m-toggle" class="ext-pill-btn solid">Disable</button>
          <button type="button" id="ext-m-pin" class="ext-pill-btn">Pin to Toolbar</button>
          <button type="button" id="ext-m-update" class="ext-pill-btn">Update</button>
          <button type="button" id="ext-m-dash" class="ext-pill-btn" style="display:none;">Dashboard</button>
        </div>
        <button type="button" id="ext-m-remove" class="ext-pill-btn danger">Remove</button>
      </div>
    </div>
  </div>
</div>"#,
        vane_logo_svg(30),
        data.extensions.len()
    );
    ("Extensions".to_string(), page_shell("Extensions", data, &body))
}

fn build_settings(data: &InternalPageData) -> (String, String) {
    let light_cls = if !data.dark_mode { "btn-ghost active" } else { "btn-ghost" };
    let dark_cls = if data.dark_mode { "btn-ghost active" } else { "btn-ghost" };

    let engines = [
        ("Google", "google"),
        ("DuckDuckGo", "duckduckgo"),
        ("Bing", "bing"),
        ("Brave", "brave"),
        ("Startpage", "startpage"),
    ];
    let mut engine_html = String::from(r#"<div class="controls-row">"#);
    for (label, id) in engines {
        let cls = if data.search_engine_id == id {
            "btn-ghost active"
        } else {
            "btn-ghost"
        };
        engine_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="search_engine:{id}">{label}</button>"#
        ));
    }
    engine_html.push_str("</div>");

    let restore_cls = if data.startup_mode_id == "restore" {
        "btn-ghost active"
    } else {
        "btn-ghost"
    };
    let newtab_cls = if data.startup_mode_id == "newtab" {
        "btn-ghost active"
    } else {
        "btn-ghost"
    };
    let pins_btn = if data.show_newtab_pins {
        r#"<button type="button" class="btn-ghost active" data-cmd="newtab_pins_toggle">Shown</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="newtab_pins_toggle">Hidden</button>"#
    };
    let recent_btn = if data.show_newtab_recent {
        r#"<button type="button" class="btn-ghost active" data-cmd="newtab_recent_toggle">Shown</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="newtab_recent_toggle">Hidden</button>"#
    };

    let swatches = [
        ("Cloud", "cloud", "#3B6CF5"),
        ("Blossom", "blossom", "#D94E7A"),
        ("Sage", "sage", "#228B65"),
        ("Lavender", "lavender", "#6D56D6"),
        ("Paper", "paper", "#2E3544"),
    ];
    let mut swatch_html = String::from(r#"<div class="swatches">"#);
    for (label, id, hex) in swatches {
        let cls = if data.accent_name.eq_ignore_ascii_case(label) {
            "swatch active"
        } else {
            "swatch"
        };
        swatch_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="accent:{id}"><span class="dot" style="background:{hex};"></span>{label}</button>"#
        ));
    }
    swatch_html.push_str("</div>");

    let shield_btn = if data.shield_enabled {
        r#"<button type="button" class="btn-ghost active" data-cmd="shield_toggle">On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="shield_toggle">Off</button>"#
    };

    let sleep_opts = [("1 min", 60u64), ("5 min", 300), ("15 min", 900), ("30 min", 1800), ("Never", 0)];
    let mut sleep_html = String::from(r#"<div class="controls-row">"#);
    for (label, secs) in sleep_opts {
        let cls = if data.idle_suspend_secs == secs {
            "btn-ghost active"
        } else {
            "btn-ghost"
        };
        sleep_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="idle_secs:{secs}">{label}</button>"#
        ));
    }
    sleep_html.push_str("</div>");

    let mut dns_html = String::from(r#"<div class="controls-row">"#);
    for (label, id) in [
        ("Cloudflare (1.1.1.1)", "cloudflare"),
        ("Quad9 (9.9.9.9)", "quad9"),
        ("Google (8.8.8.8)", "google"),
        ("System default", "system"),
    ] {
        let cls = if data.dns_provider_id == id {
            "btn-ghost active"
        } else {
            "btn-ghost"
        };
        dns_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="dns:{id}">{label}</button>"#
        ));
    }
    dns_html.push_str("</div>");

    let dnt_btn = if data.send_dnt {
        r#"<button type="button" class="btn-ghost active" data-cmd="dnt_toggle">On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="dnt_toggle">Off</button>"#
    };
    let cookies_btn = if data.block_third_party_cookies {
        r#"<button type="button" class="btn-ghost active" data-cmd="cookies_toggle">Blocked</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="cookies_toggle">Allowed</button>"#
    };
    let drm_btn = if data.enable_drm {
        r#"<button type="button" class="btn-ghost active" data-cmd="drm_toggle">Allowed</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="drm_toggle">Off</button>"#
    };
    let media_pill_btn = if data.show_media_pill {
        r#"<button type="button" class="btn-ghost active" data-cmd="media_pill_toggle">Shown</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="media_pill_toggle">Hidden</button>"#
    };
    let shield_sub = if data.ublock_active {
        "uBlock Origin Lite is active; built-in JS Shield is automatically paused.".to_string()
    } else {
        format!("{} tracker requests blocked in this profile", data.blocked_total)
    };

    let mut blocked_hosts_html = String::new();
    for host in &data.custom_blocked_hosts {
        blocked_hosts_html.push_str(&format!(
            r#"<div class="row"><span class="row-title">{}</span><button type="button" class="btn-ghost" data-cmd="unblock_host:{}">Remove</button></div>"#,
            html_escape(host),
            html_escape(host)
        ));
    }

    let news_off_cls = if data.news_feed_mode_id == "off" { "btn-ghost active" } else { "btn-ghost" };
    let news_part_cls = if data.news_feed_mode_id == "partial" { "btn-ghost active" } else { "btn-ghost" };
    let news_full_cls = if data.news_feed_mode_id == "full" { "btn-ghost active" } else { "btn-ghost" };
    let ask_dl_btn = if data.ask_download_location {
        r#"<button type="button" class="btn-ghost active" data-cmd="ask_dl_toggle">Ask every file</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="ask_dl_toggle">Auto-save</button>"#
    };
    let auto_pip_btn = if data.auto_pip_on_switch {
        r#"<button type="button" class="btn-ghost active" data-cmd="auto_pip_toggle">On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="auto_pip_toggle">Off</button>"#
    };
    let qs_hist_btn = if data.quick_search_show_history {
        r#"<button type="button" class="btn-ghost active" data-cmd="qs_history_toggle">Shown</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="qs_history_toggle">Hidden</button>"#
    };
    let qs_site_btn = if data.quick_search_site_default {
        r#"<button type="button" class="btn-ghost active" data-cmd="qs_site_toggle">Active tab site</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="qs_site_toggle">Universal search</button>"#
    };
    let mut boost_html = String::from(r#"<div class="controls-row">"#);
    for pct in [100u16, 150, 200, 300] {
        let cls = if data.audio_boost_pct == pct { "btn-ghost active" } else { "btn-ghost" };
        boost_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="audio_boost:{pct}">{pct}%</button>"#
        ));
    }
    boost_html.push_str("</div>");
    let mut spatial_html = String::from(r#"<div class="controls-row">"#);
    for (lbl, id) in [
        ("Off", "off"),
        ("Spatial 3D", "spatial_3d"),
        ("Studio Clarity", "studio_clarity"),
        ("Bass Boost", "bass_boost"),
    ] {
        let cls = if data.audio_spatial_mode_id == id { "btn-ghost active" } else { "btn-ghost" };
        spatial_html.push_str(&format!(
            r#"<button type="button" class="{cls}" data-cmd="audio_spatial:{id}">{lbl}</button>"#
        ));
    }
    spatial_html.push_str("</div>");
    let update_link_btn = if data.adblock_update_available && data.adblock_can_install {
        r#"<button type="button" class="btn-primary" data-cmd="adblock_install_update">Install Update</button>"#.to_string()
    } else if data.adblock_update_available && !data.adblock_update_url.is_empty() {
        format!(
            r#"<button type="button" class="btn-primary" data-cmd="open_url:{}">Get Update</button>"#,
            html_escape(&data.adblock_update_url)
        )
    } else {
        String::new()
    };
    let auto_upd_btn = if data.adblock_auto_update {
        r#"<button type="button" class="btn-ghost active" data-cmd="adblock_auto_toggle">Auto: On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="adblock_auto_toggle">Auto: Off</button>"#
    };
    let color_val = if data.custom_accent_hex.starts_with('#') && data.custom_accent_hex.len() == 7 {
        data.custom_accent_hex.as_str()
    } else {
        data.accent_hex.as_str()
    };

    let vane_ver = env!("CARGO_PKG_VERSION");
    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Settings</h1>
        <p class="page-sub">Vane {vane_ver} · Built by KOI · vEngine {}</p>
      </div>
    </div>
  </div>
  {}
  <section class="group">
    <h2 class="group-title">vCore · General &amp; Start Page</h2>
    <div class="sf-card">
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Default search engine</p><p class="row-sub">Used for universal address bar and quick search</p></div>
        {engine_html}
      </div>
      <div class="sf-row">
        <div><p class="row-title">On startup</p><p class="row-sub">Choose what Vane opens when launched</p></div>
        <div class="controls-row">
          <button type="button" class="{restore_cls}" data-cmd="startup:restore">Restore tabs</button>
          <button type="button" class="{newtab_cls}" data-cmd="startup:newtab">New Tab</button>
        </div>
      </div>
      <div class="sf-row">
        <div><p class="row-title">Start Page Media Insights</p><p class="row-sub">Zero-tracking Tech, World &amp; Culture RSS feed</p></div>
        <div class="controls-row">
          <button type="button" class="{news_off_cls}" data-cmd="news_mode:off">Off</button>
          <button type="button" class="{news_part_cls}" data-cmd="news_mode:partial">Partial</button>
          <button type="button" class="{news_full_cls}" data-cmd="news_mode:full">Full</button>
        </div>
      </div>
      <div class="sf-row">
        <div><p class="row-title">Favorites &amp; Recently Visited</p><p class="row-sub">Control which Start Page sections are visible</p></div>
        <div class="controls-row">{pins_btn}{recent_btn}</div>
      </div>
      <div class="sf-row">
        <div><p class="row-title">Universal Search (Ctrl+Space)</p><p class="row-sub">History suggestions and default search scope</p></div>
        <div class="controls-row">{qs_hist_btn}{qs_site_btn}</div>
      </div>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">vElements · Appearance</h2>
    <div class="sf-card">
      <div class="sf-row">
        <div><p class="row-title">Theme mode</p><p class="row-sub">Choose light or dark chrome and internal pages</p></div>
        <div class="controls-row">
          <button type="button" class="{light_cls}" data-cmd="theme:light">Light</button>
          <button type="button" class="{dark_cls}" data-cmd="theme:dark">Dark</button>
        </div>
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Accent color</p><p class="row-sub">Pick a preset or choose any custom browser frame color</p></div>
        {swatch_html}
        <div class="controls-row">
          <input id="vane-custom-color" type="color" value="{}" style="width:40px;height:30px;border:1px solid var(--border);border-radius:8px;background:transparent;cursor:pointer;" aria-label="Custom browser color">
          <button type="button" class="btn-ghost" data-cmd="custom_color:reset">Reset Custom Color</button>
        </div>
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Start Page Wallpaper</p><p class="row-sub">Scenic preset or upload any PNG/JPEG/WebP image</p></div>
        <div class="controls-row">
          <button type="button" class="btn-ghost" data-cmd="wallpaper:none">None</button>
          <button type="button" class="btn-ghost" data-cmd="wallpaper:preset:nordic_mist">Mist</button>
          <button type="button" class="btn-ghost" data-cmd="wallpaper:preset:cobalt_wave">Cobalt</button>
          <button type="button" class="btn-ghost" data-cmd="wallpaper:preset:alpine_dusk">Dusk</button>
          <button type="button" class="btn-ghost" data-cmd="wallpaper:preset:warm_sand">Sand</button>
          <button type="button" class="btn-ghost" data-cmd="wallpaper:preset:midnight_aurora">Aurora</button>
          <button type="button" class="btn-primary" data-cmd="wallpaper_pick">Choose Image...</button>
        </div>
      </div>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">vShield · Privacy &amp; Ad Blocker</h2>
    <div class="sf-card">
      <div class="sf-row">
        <div><p class="row-title">uBlock Origin Lite &amp; Shield</p><p class="row-sub">{shield_sub}</p></div>
        {shield_btn}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Ad Blocker Updates</p><p class="row-sub">{}</p></div>
        <div class="controls-row">
          {auto_upd_btn}
          <button type="button" class="btn-ghost" data-cmd="adblock_check_update">Check Now</button>
          {update_link_btn}
        </div>
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Encrypted DNS (DoH)</p><p class="row-sub">Bypasses local ISP DNS tampering (restart Vane to apply)</p></div>
        {dns_html}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Block third-party cookies</p><p class="row-sub">Applies to new vEngine site contexts (restart Vane to apply)</p></div>
        {cookies_btn}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Send Do Not Track</p><p class="row-sub">Request sites not to track browsing activity</p></div>
        {dnt_btn}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Private browsing</p><p class="row-sub">{} private tab(s) open (not saved to history or disk)</p></div>
        <button type="button" class="btn-ghost" data-cmd="new_private_tab">New Private Tab</button>
      </div>
      <div class="sf-row">
        <div><p class="row-title">Browsing data</p><p class="row-sub">Clear history, download list, or vEngine cache and cookies</p></div>
        <div class="controls-row">
          <button type="button" class="btn-ghost" data-cmd="clear_history">Clear history</button>
          <button type="button" class="btn-ghost" data-cmd="clear_downloads">Clear downloads</button>
          <button type="button" class="btn-ghost" data-cmd="clear_browsing_data">Clear cache</button>
        </div>
      </div>
    </div>
    <form id="vane-block-form" class="inline-form" style="margin-top:10px;">
      <input id="vane-block-input" class="text-input" type="text" placeholder="Add domain to block (for example tracker.example)" aria-label="Custom blocked domain">
      <button type="submit" class="btn-primary">Block</button>
    </form>
    <div style="margin-top: 8px;">{blocked_hosts_html}</div>
  </section>
  <section class="group">
    <h2 class="group-title">vTransfers · Downloads</h2>
    <div class="sf-card">
      <div class="sf-row">
        <div><p class="row-title">Ask where to save each file</p><p class="row-sub">Opens Windows Save As dialog before starting a download</p></div>
        {ask_dl_btn}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Download folder</p><p class="row-sub">{}</p></div>
        <button type="button" class="btn-ghost" data-cmd="dl_open_folder">Open in Explorer</button>
      </div>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">vAcoustics · Spatial Audio</h2>
    <div class="sf-card">
      <div class="sf-row">
        <div><p class="row-title">Sidebar media playback pill</p><p class="row-sub">Control audio and video playback from the bottom of the sidebar</p></div>
        {media_pill_btn}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Auto-PiP on tab switch</p><p class="row-sub">Automatically pops playing video into Picture-in-Picture when switching tabs</p></div>
        {auto_pip_btn}
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Volume Boost</p><p class="row-sub">Up to 300% Web Audio amplification with soft limiter to prevent clipping</p></div>
        {boost_html}
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">3D Audio Enhancement</p><p class="row-sub">Mid-Side stereo widener, Haas spatial crossfeed &amp; 4-band EQ</p></div>
        {spatial_html}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Protected Media (DRM)</p><p class="row-sub">Enables Widevine and PlayReady streaming (Netflix, Spotify, Disney+)</p></div>
        {drm_btn}
      </div>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">vPulse · Tabs &amp; Performance</h2>
    <div class="sf-card">
      <div class="sf-row">
        <div><p class="row-title">Active tab zoom</p><p class="row-sub">Currently {}%</p></div>
        <div class="controls-row">
          <button type="button" class="btn-ghost" data-cmd="zoom:out">-</button>
          <button type="button" class="btn-ghost" data-cmd="zoom:reset">Reset</button>
          <button type="button" class="btn-ghost" data-cmd="zoom:in">+</button>
        </div>
      </div>
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">Auto-sleep idle background tabs</p><p class="row-sub">{} open, {} sleeping</p></div>
        {sleep_html}
      </div>
      <div class="sf-row">
        <div><p class="row-title">Developer Tools &amp; Inspector</p><p class="row-sub">Inspect the active page (F12) or reclaim RAM now</p></div>
        <div class="controls-row">
          <button type="button" class="btn-ghost" data-cmd="sleep_idle">Sleep idle tabs</button>
          <button type="button" class="btn-ghost" data-cmd="devtools">Open DevTools</button>
          <button type="button" class="btn-ghost" data-nav="vane://inspector">Inspector</button>
        </div>
      </div>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">Features (Master Toggles)</h2>
    <div class="sf-card">
      <div class="sf-row"><div><p class="row-title">Vane AI Assistant</p><p class="row-sub">Hovering AI capsule &amp; Circle-to-Search</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:vane_ai">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Vane Acoustics DSP</p><p class="row-sub">Volume boost, 10-band EQ &amp; 3D soundstage</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:vane_acoustics">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Tab Hover Previews</p><p class="row-sub">Live visual thumbnails when hovering tabs</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:tab_previews">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Start Page Privacy Dashboard</p><p class="row-sub">Blocked tracker &amp; content-shield stats card</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:privacy_report">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Vane Command (Ctrl+Space)</p><p class="row-sub">Universal search, math, currency &amp; unit conversions</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:universal_search">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Smart Tab Memory</p><p class="row-sub">Keeps recently used &amp; media tabs warm in RAM so switching never reloads</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:smart_memory">{}</button></div>
      <div class="sf-row"><div><p class="row-title">Vane PDF Studio</p><p class="row-sub">Built-in PDF reader, annotator &amp; editor</p></div><button type="button" class="btn-ghost {}" data-cmd="feature_toggle:pdf_studio">{}</button></div>
    </div>
  </section>
</main>"#,
        vane_logo_svg(34),
        html_escape(&data.webview2_version),
        page_nav("vane://settings"),
        html_escape(color_val),
        html_escape(&data.adblock_update_status),
        data.private_tab_count,
        html_escape(if data.download_dir.is_empty() { "System Downloads folder" } else { &data.download_dir }),
        data.zoom_pct,
        data.tab_count,
        data.suspended_count,
        if data.enable_vane_ai { "active" } else { "" }, if data.enable_vane_ai { "On" } else { "Off" },
        if data.enable_vane_acoustics { "active" } else { "" }, if data.enable_vane_acoustics { "On" } else { "Off" },
        if data.enable_tab_previews { "active" } else { "" }, if data.enable_tab_previews { "On" } else { "Off" },
        if data.enable_privacy_report { "active" } else { "" }, if data.enable_privacy_report { "On" } else { "Off" },
        if data.enable_universal_search { "active" } else { "" }, if data.enable_universal_search { "On" } else { "Off" },
        if data.enable_smart_memory { "active" } else { "" }, if data.enable_smart_memory { "On" } else { "Off" },
        if data.pdf_studio_enabled { "active" } else { "" }, if data.pdf_studio_enabled { "On" } else { "Off" },
    );
    ("Settings".to_string(), page_shell("Settings", data, &body))
}

fn build_inspector(data: &InternalPageData) -> (String, String) {
    let total_ram = data.main_ram_mb + data.child_ram_mb;
    let total_procs = 1 + data.child_process_count;
    let ublock_status = if data.ublock_active {
        r#"<span class="badge on">uBlock Origin Lite (MV3)</span>"#
    } else if data.shield_enabled {
        r#"<span class="badge on">Vane Shield JS</span>"#
    } else {
        r#"<span class="badge off">Paused</span>"#
    };

    let mut ext_rows = String::new();
    if data.extensions.is_empty() {
        ext_rows.push_str(
            r#"<div class="row"><div><p class="row-title">No unpacked extensions loaded</p><p class="row-sub">Place MV2/MV3 folders inside extensions/</p></div><span class="badge off">None</span></div>"#,
        );
    } else {
        for ext in &data.extensions {
            let b = if ext.enabled {
                r#"<span class="badge on">Active</span>"#
            } else {
                r#"<span class="badge off">Disabled</span>"#
            };
            ext_rows.push_str(&format!(
                r#"<div class="row"><div><p class="row-title">{}</p><p class="row-sub">vExtensions package · {} v{}</p></div>{b}</div>"#,
                html_escape(&ext.name),
                html_escape(&ext.mv_label),
                html_escape(&ext.version)
            ));
        }
    }

    let ext_low = data.extensions.iter().filter(|e| e.risk_level == "low").count();
    let ext_mod = data.extensions.iter().filter(|e| e.risk_level == "moderate").count();
    let ext_high = data.extensions.iter().filter(|e| e.risk_level == "high").count();
    let report = crate::build_vengine_report(
        &data.webview2_version,
        1 + data.child_process_count,
        data.tab_count.saturating_sub(data.suspended_count),
        data.suspended_count,
        data.enable_drm,
        data.enable_vane_acoustics,
        ext_low,
        ext_mod,
        ext_high,
    );
    let sample_html = r#"<html><body><div id="hero" class="card"><h1>Vane</h1><p>Independent from-scratch Rust core pipeline running vHTML5, vCSS, vLayout, and vNet Trie.</p><a href="https://example.com">Docs</a></div></body></html>"#;
    let native_bench = crate::run_native_benchmark(sample_html, vane_core::shield::BUILTIN_POPUP_AD_HOSTS);
    let schematic_svg = crate::vengine_schematic_svg();

    let mut sub_rows = String::new();
    for s in &report.subsystems {
        let b_cls = if s.status == "Audit Notice" { "badge err" } else { "badge on" };
        sub_rows.push_str(&format!(
            r#"<div class="row"><div><p class="row-title">{}</p><p class="row-sub">{} · {}</p></div><span class="{b_cls}">{}</span></div>"#,
            html_escape(s.name),
            html_escape(&s.stack),
            html_escape(&s.detail),
            html_escape(s.status),
        ));
    }

    let vmodulo = crate::build_vmodulo_runtime(
        &data.webview2_version,
        &data.vengine_render_mode,
        data.native_tab_count,
        1 + data.child_process_count,
        data.tab_count.saturating_sub(data.suspended_count),
        data.suspended_count,
        data.enable_drm,
        data.enable_vane_acoustics,
        data.shield_enabled,
        data.blocked_total,
        data.extensions.len(),
        ext_high,
    );
    let mut vmodulo_rows = String::new();
    for m in &vmodulo.modules {
        let iso_tag = if m.isolated { "Isolated" } else { "Core" };
        let b_cls = if m.status == "Audit Notice" { "badge err" } else { "badge on" };
        vmodulo_rows.push_str(&format!(
            r#"<div class="row"><div><p class="row-title">{} <span style="font-size:11px;font-weight:600;color:var(--muted);">· {} · {iso_tag}</span></p><p class="row-sub">{}</p></div><span class="{b_cls}">{}</span></div>"#,
            html_escape(m.name),
            html_escape(m.category),
            html_escape(&m.detail),
            html_escape(m.status),
        ));
    }

    let libs = [
        ("vane-sdk", "0.3.0", "Pure-Rust browser SDK: vNet, vHTML5, vCSS, vJS, taffy Flex/Grid, resvg SVG, WebP/GIF/PNG/JPEG & SPA Hydration"),
        ("vane-app", "1.6.11", "VaneOS desktop shell, vElements adaptive UI, vMotion springs & state orchestration"),
        ("vane-engine", "1.6.11", "vEngine + vModulo subsystems (vRenderM, vElements, vMedia, vAudio, vNet, vShield, vExtensions)"),
        ("vane-core", "1.6.11", "Vane Command evaluator, extension permission auditor, notes, vault & atomic store"),
        ("boa_engine", "0.20", "100% pure-Rust ECMAScript engine powering sandboxed vJS & interactive console REPL"),
        ("taffy / resvg", "0.7 / 0.45", "Pure-Rust CSS Flexbox & Grid layout solver and SVG vector rasterizer (tiny-skia)"),
        ("wry", "0.58.2", "Cross-platform compatibility viewport bridge during vRenderM migration"),
        ("cpal / rustfft", "0.15.3 / 6.4.1", "Live WASAPI loopback audio capture and 2048-pt Hann FFT spectrum analyzer"),
        ("window-vibrancy / material-colors", "0.6.0 / 0.4.2", "Native Mica/Acrylic/Tabbed glass and Material You HCT color roles"),
        ("zip", "2.6.1", "Pure-Rust streaming CRX3/ZIP extension unpacker with zip-slip protection"),
        ("eframe / egui / egui_glow", "0.31.1", "Immediate-mode GPU UI renderer (OpenGL)"),
        ("windows-sys", "0.59.0", "Direct Win32 WinHTTP, DWM, canvas brush sync, clipper docking & AppUserModelID"),
        ("cookie / flate2 / zune-jpeg", "0.18 / 1.1 / 0.5", "RFC 6265 cookie jar, gzip/deflate fallback decompression & pure-Rust JPEG codec"),
        ("serde / serde_json / url / image", "1.x / 2.5 / 0.25", "Atomic JSON persistence, WHATWG URL normalization, PNG/ICO codecs"),
    ];
    let mut lib_rows = String::new();
    for (name, ver, role) in libs {
        lib_rows.push_str(&format!(
            r#"<div class="row"><div style="min-width:0;"><p class="row-title">{}</p><p class="row-sub">{}</p></div><span class="badge" style="font-variant-numeric:tabular-nums;">v{}</span></div>"#,
            html_escape(name),
            html_escape(role),
            html_escape(ver)
        ));
    }
    lib_rows.push_str(&format!(
        r#"<div class="row"><div style="min-width:0;"><p class="row-title">vEngine Core Runtime</p><p class="row-sub">vRenderM, vElements, vMedia, vAudio, vMotion, vNet, vShield &amp; Protected Streaming</p></div><span class="badge on" style="font-variant-numeric:tabular-nums;">{}</span></div>"#,
        html_escape(&data.webview2_version)
    ));

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">VaneOS · vEngine Inspector</h1>
        <p class="page-sub">VaneOS &rarr; vEngine &rarr; vModulo ({} modules) · {}</p>
      </div>
    </div>
    <div class="controls-row">
      <button type="button" class="btn-ghost" data-cmd="sleep_idle">Sleep Idle Tabs</button>
      <button type="button" class="btn-primary" data-cmd="refresh_inspector">Refresh</button>
    </div>
  </div>
  {}
  <section class="group">
    <h2 class="group-title">VaneOS Engine Migration Scorecard</h2>
    <div class="row">
      <div><p class="row-title">Active Rendering Strategy</p><p class="row-sub">vEngine 158 D3D11 GPU OSR powered by VaneSDK v0.5.0 (VaneShield + vJS + Chrome Extensions)</p></div>
      <span class="badge on">{}</span>
    </div>
    <div class="row">
      <div><p class="row-title">VaneSDK Pure-Rust Status</p><p class="row-sub">{} of {} vModulo modules pure-Rust · {} active vRenderM Native tab(s) running with zero bridge host</p></div>
      <span class="badge on" style="font-variant-numeric:tabular-nums;">VaneSDK v0.5.0 Active</span>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">Process and Memory Telemetry</h2>
    <div class="row">
      <div><p class="row-title">VaneOS Desktop Shell (Rust)</p><p class="row-sub">PID {} · AppUserModelID: Vane.Browser.Desktop</p></div>
      <span class="badge" style="font-variant-numeric:tabular-nums;">{:.1} MB</span>
    </div>
    <div class="row">
      <div><p class="row-title">vEngine Sandboxed Helpers and Site Processes</p><p class="row-sub">{} isolated vModulo process(es) · vRenderM, vNet, vMedia, vAudio</p></div>
      <span class="badge" style="font-variant-numeric:tabular-nums;">{:.1} MB</span>
    </div>
    <div class="row">
      <div><p class="row-title">Total Working Set</p><p class="row-sub">{} process(es) · {} open tab(s) · {} sleeping · {} private</p></div>
      <span class="badge on" style="font-variant-numeric:tabular-nums;">{:.1} MB</span>
    </div>
    <div class="row">
      <div><p class="row-title">Network and Privacy Shield</p><p class="row-sub">DNS: {} · {} tracker request(s) blocked</p></div>
      {ublock_status}
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">Architecture Differentiators</h2>
    <div class="row"><div><p class="row-title">VaneOS Native Micro-Shell</p><p class="row-sub">Zero Electron/JS overhead in browser chrome; atomic crash-safe state persistence</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Strict Site Isolation</p><p class="row-sub">Per-site process isolation keeps cross-origin documents in separate sandboxed vRenderM hosts</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">vElements Adaptive UI Engine</p><p class="row-sub">Persistent responsive density and collision-proof layout budgets across every viewport size</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Contextual Universal Launcher (Ctrl+Space)</p><p class="row-sub">Automatically scopes search to active site (YouTube, GitHub, Reddit) or universal Google</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Tab-Bound Split View &amp; Tab Groups</p><p class="row-sub">Split pairs stay attached to their tabs while new tabs open full-width cleanly</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Media Pipe &amp; Force-Enabled PiP (Alt+P)</p><p class="row-sub">Sidebar seekable media control and Picture-in-Picture even when pages suppress it</p></div><span class="badge on">Active</span></div>
  </section>
  <section class="group">
    <h2 class="group-title">vEngine Architecture Schematic</h2>
    <div style="padding:14px 16px 8px;">{schematic_svg}</div>
    <div class="row"><div><p class="row-title">Native Rust Pipeline Benchmark</p><p class="row-sub">{} DOM node(s) · {} layout box(es) · {} reversed-domain trie rule(s)</p></div><span class="badge on" style="font-variant-numeric:tabular-nums;">Parse {}µs · Style {}µs · Layout {}µs · Trie {}ns</span></div>
  </section>
  <section class="group">
    <h2 class="group-title">vModulo Execution Modules</h2>
    {vmodulo_rows}
  </section>
  <section class="group">
    <h2 class="group-title">vEngine Core Subsystems</h2>
    {sub_rows}
  </section>
  <section class="group">
    <h2 class="group-title">Running Libraries and Crates</h2>
    {lib_rows}
  </section>
  <section class="group">
    <h2 class="group-title">Loaded Extensions</h2>
    {ext_rows}
  </section>
</main>"#,
        vane_logo_svg(34),
        vmodulo.active_count,
        html_escape(&data.engine_status_summary),
        page_nav("vane://inspector"),
        html_escape(&data.vengine_render_mode),
        vmodulo.active_count.saturating_sub(1),
        vmodulo.active_count,
        data.native_tab_count,
        data.main_pid,
        data.main_ram_mb,
        data.child_process_count,
        data.child_ram_mb,
        total_procs,
        data.tab_count,
        data.suspended_count,
        data.private_tab_count,
        total_ram,
        html_escape(&data.dns_provider_label),
        data.blocked_total,
        native_bench.node_count,
        native_bench.box_count,
        native_bench.trie_rules,
        native_bench.parse_us,
        native_bench.style_us,
        native_bench.layout_us,
        native_bench.trie_lookup_ns
    );
    (
        "Runtime Inspector".to_string(),
        page_shell("Runtime Inspector", data, &body),
    )
}

fn build_pdf_studio(data: &InternalPageData) -> (String, String) {
    let dark = if data.dark_mode { "dark" } else { "light" };
    let accent = html_escape(&data.accent_hex);
    let logo = vane_logo_svg(22);
    let html = format!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="{dark}">
<head>
<meta charset="utf-8">
<title>Vane PDF Studio</title>
<script src="https://cdnjs.cloudflare.com/ajax/libs/pdf.js/3.11.174/pdf.min.js" defer></script>
<style>
:root {{
  --bg-base: #E7ECF4;
  --chrome: rgba(255,255,255,0.68);
  --chrome-strong: rgba(255,255,255,0.86);
  --chrome-2: rgba(244,247,252,0.58);
  --border: rgba(15,23,42,0.10);
  --specular: inset 0 1px 0 rgba(255,255,255,0.78), inset 0 -0.5px 0 rgba(15,23,42,0.05);
  --glass-blur: blur(22px) saturate(185%);
  --ink: #141821;
  --muted: #525D70;
  --accent: {accent};
  --accent-soft: rgba(37,99,235,0.13);
  --shadow: 0 12px 32px rgba(15,23,42,0.10), 0 2px 6px rgba(15,23,42,0.06);
  --paper-shadow: 0 18px 44px rgba(15,23,42,0.16), 0 2px 8px rgba(15,23,42,0.08);
}}
html[data-theme="dark"] {{
  --bg-base: #0E1013;
  --chrome: rgba(28,31,36,0.82);
  --chrome-strong: rgba(28,31,36,0.94);
  --chrome-2: rgba(18,20,24,0.78);
  --border: rgba(255,255,255,0.09);
  --specular: inset 0 1px 0 rgba(255,255,255,0.14), inset 0 -0.5px 0 rgba(0,0,0,0.32);
  --ink: #F4F6FA;
  --muted: #97A0AE;
  --accent-soft: rgba(96,165,250,0.22);
  --shadow: 0 14px 36px rgba(0,0,0,0.44), 0 2px 8px rgba(0,0,0,0.24);
  --paper-shadow: 0 20px 52px rgba(0,0,0,0.56), 0 2px 10px rgba(0,0,0,0.32);
}}
* {{ box-sizing: border-box; }}
html, body {{
  margin: 0; padding: 0; height: 100vh; overflow: hidden;
  font-family: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI", system-ui, sans-serif;
  background:
    radial-gradient(900px 520px at 8% 0%, rgba(59,108,245,0.14), transparent 62%),
    radial-gradient(760px 460px at 92% 6%, rgba(125,180,255,0.16), transparent 60%),
    radial-gradient(700px 520px at 50% 100%, rgba(186,204,235,0.20), transparent 64%),
    var(--bg-base);
  color: var(--ink); font-size: 12px;
  -webkit-font-smoothing: antialiased;
}}
html[data-theme="dark"] body {{
  background:
    radial-gradient(900px 520px at 8% 0%, rgba(59,108,245,0.20), transparent 62%),
    radial-gradient(780px 460px at 92% 10%, rgba(99,102,241,0.16), transparent 60%),
    radial-gradient(760px 520px at 50% 100%, rgba(30,41,59,0.55), transparent 65%),
    var(--bg-base);
}}
::-webkit-scrollbar {{ width: 6px; height: 6px; }}
::-webkit-scrollbar-track {{ background: transparent; }}
::-webkit-scrollbar-thumb {{ background: rgba(120,130,150,0.36); border-radius: 999px; }}
::-webkit-scrollbar-thumb:hover {{ background: rgba(120,130,150,0.58); }}
.studio {{ display: flex; flex-direction: column; height: 100vh; gap: 8px; padding: 8px 10px; }}
.ribbon {{
  height: 46px; flex: 0 0 46px; display: flex; align-items: center; gap: 6px;
  padding: 0 12px; background: var(--chrome);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 14px;
  box-shadow: var(--specular), var(--shadow);
  overflow-x: auto; white-space: nowrap;
}}
.ribbon::-webkit-scrollbar {{ height: 0; }}
.brand {{ display: flex; align-items: center; gap: 7px; padding-right: 10px; border-right: 1px solid var(--border); }}
.doc-name {{
  border: 0; background: transparent; color: var(--ink); font-weight: 600; font-size: 12.2px;
  width: 142px; padding: 4px 8px; border-radius: 8px;
  transition: background 120ms ease;
}}
.doc-name:hover, .doc-name:focus {{ background: rgba(128,136,155,0.14); outline: none; }}
.sep {{ width: 1px; height: 20px; background: var(--border); margin: 0 3px; flex-shrink: 0; }}
.tb {{
  height: 30px; min-width: 30px; padding: 0 8px; border-radius: 9px;
  border: 1px solid transparent; background: transparent; color: var(--ink);
  display: inline-flex; align-items: center; justify-content: center; gap: 5px;
  font-size: 11.5px; font-weight: 500; cursor: pointer; flex-shrink: 0;
  transition: background 120ms ease, color 120ms ease, border-color 120ms ease, box-shadow 120ms ease;
}}
.tb:hover {{ background: rgba(128,136,155,0.15); border-color: var(--border); box-shadow: inset 0 1px 0 rgba(255,255,255,0.42); }}
.tb.active {{ background: var(--accent-soft); color: var(--accent); border-color: color-mix(in srgb, var(--accent) 55%, transparent); font-weight: 600; box-shadow: inset 0 1px 0 rgba(255,255,255,0.42); }}
.tb.primary {{ background: var(--accent); color: #FFFFFF; border-color: rgba(255,255,255,0.18); font-weight: 600; box-shadow: inset 0 1px 0 rgba(255,255,255,0.34), 0 4px 12px var(--accent-soft); }}
.tb.primary:hover {{ filter: brightness(1.07); }}
.inline-pdf-inp {{
  position: absolute; z-index: 20; min-width: 170px; max-width: 280px;
  background: var(--chrome-strong); color: var(--ink); border: 2px solid var(--accent);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border-radius: 10px; padding: 6px 10px; font-size: 13px;
  box-shadow: var(--shadow); outline: none;
}}
.stage.drag-over {{ outline: 2.5px dashed var(--accent); outline-offset: -10px; border-radius: 14px; }}
.tb svg {{ width: 15px; height: 15px; stroke: currentColor; fill: none; stroke-width: 1.85; stroke-linecap: round; stroke-linejoin: round; }}
.page-pill {{
  font-size: 11.5px; color: var(--muted); font-variant-numeric: tabular-nums;
  padding: 0 5px;
}}
.work {{ flex: 1; display: flex; min-height: 0; position: relative; gap: 8px; }}
.rail-l {{
  width: 188px; flex: 0 0 188px; background: var(--chrome-2);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 14px;
  box-shadow: var(--specular), var(--shadow);
  display: flex; flex-direction: column; overflow: hidden;
  transition: width 160ms ease, opacity 140ms ease;
}}
.rail-l.collapsed {{ width: 0; flex-basis: 0; overflow: hidden; border: 0; opacity: 0; pointer-events: none; }}
.rail-r {{
  width: 248px; flex: 0 0 248px; background: var(--chrome);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 14px;
  box-shadow: var(--specular), var(--shadow);
  display: flex; flex-direction: column;
  overflow-y: auto; transition: width 160ms ease, opacity 140ms ease;
}}
.rail-r.collapsed {{ width: 0; flex-basis: 0; overflow: hidden; border: 0; opacity: 0; pointer-events: none; }}
.rail-hdr {{
  height: 36px; display: flex; align-items: center; justify-content: space-between;
  padding: 0 12px; border-bottom: 1px solid var(--border); font-weight: 600; font-size: 11.2px;
  color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em;
}}
.thumb-list {{ flex: 1; overflow-y: auto; padding: 10px; display: flex; flex-direction: column; gap: 10px; }}
.thumb-card {{
  border: 1.5px solid var(--border); border-radius: 10px; background: rgba(255,255,255,0.88); padding: 5px;
  cursor: pointer; position: relative; box-shadow: 0 2px 8px rgba(15,23,42,0.08);
  transition: border-color 120ms ease, transform 120ms ease, box-shadow 120ms ease;
}}
.thumb-card:hover {{ transform: translateY(-1px); }}
.thumb-card.active {{ border-color: var(--accent); box-shadow: 0 0 0 2px var(--accent-soft); }}
.thumb-card canvas {{ width: 100%; display: block; border-radius: 6px; }}
.thumb-foot {{
  display: flex; align-items: center; justify-content: space-between; margin-top: 4px;
  font-size: 11px; color: #334155;
}}
.thumb-acts button {{
  border: 0; background: #F1F5F9; color: #334155; border-radius: 5px;
  padding: 1px 5px; font-size: 11px; cursor: pointer; margin-left: 2px;
}}
.thumb-acts button:hover {{ background: #E2E8F0; }}
.stage {{
  flex: 1; overflow: auto; display: flex; flex-direction: column; align-items: center;
  gap: 20px; padding: 20px 24px 48px; position: relative; border-radius: 14px;
}}
.stage.dark-paper .page-shell {{ filter: invert(0.92) hue-rotate(180deg); }}
.page-shell {{
  position: relative; background: #FFFFFF; border-radius: 8px; box-shadow: var(--paper-shadow);
  flex-shrink: 0; overflow: hidden;
}}
.page-shell canvas.pdf-layer {{ display: block; width: 100%; height: 100%; }}
.page-shell canvas.ann-layer {{
  position: absolute; inset: 0; width: 100%; height: 100%; z-index: 3; touch-action: none;
}}
.page-badge {{
  position: absolute; top: 8px; right: 8px; z-index: 5; font-size: 11px; font-weight: 600;
  background: rgba(15,23,42,0.70); backdrop-filter: blur(10px); -webkit-backdrop-filter: blur(10px);
  color: #FFFFFF; border-radius: 999px; padding: 2px 8px; pointer-events: none;
}}
.insp-sec {{ padding: 12px 14px; border-bottom: 1px solid var(--border); }}
.insp-title {{ font-size: 11px; font-weight: 700; color: var(--muted); text-transform: uppercase; letter-spacing: 0.04em; margin: 0 0 8px; }}
.swatches {{ display: grid; grid-template-columns: repeat(8, 1fr); gap: 5px; margin-bottom: 8px; }}
.sw {{
  width: 22px; height: 22px; border-radius: 6px; border: 2px solid transparent; cursor: pointer;
}}
.sw.active {{ border-color: var(--ink); transform: scale(1.08); }}
.prop-row {{ display: flex; align-items: center; justify-content: space-between; gap: 8px; margin: 6px 0; }}
.prop-row input[type="range"] {{ width: 118px; accent-color: var(--accent); }}
.comment-item {{
  background: var(--chrome-2); border: 1px solid var(--border); border-radius: 10px;
  padding: 8px 10px; margin-bottom: 6px; font-size: 11.2px; cursor: pointer;
  box-shadow: var(--specular);
}}
.comment-item strong {{ display: flex; justify-content: space-between; margin-bottom: 2px; }}
.find-bar {{
  position: fixed; top: 64px; right: 270px; z-index: 30;
  display: none; align-items: center; gap: 6px;
  background: var(--chrome-strong); backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 12px;
  padding: 7px 10px; box-shadow: var(--specular), var(--shadow);
}}
.find-bar.open {{ display: flex; }}
.find-bar input {{
  border: 1px solid var(--border); background: var(--chrome-2); color: var(--ink);
  border-radius: 8px; padding: 4px 9px; width: 170px; font-size: 12px; outline: none;
}}
.find-bar input:focus {{ border-color: var(--accent); }}
.modal-bg {{
  position: fixed; inset: 0; z-index: 60; background: rgba(10,14,24,0.40);
  backdrop-filter: blur(8px); -webkit-backdrop-filter: blur(8px);
  display: none; align-items: center; justify-content: center;
}}
.modal-bg.open {{ display: flex; }}
.modal {{
  width: 440px; max-width: 92vw; background: var(--chrome-strong);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 16px; padding: 16px;
  box-shadow: var(--specular), 0 24px 60px rgba(0,0,0,0.34);
}}
#sig-pad {{
  width: 100%; height: 150px; background: #FFFFFF; border: 1px dashed #94A3B8;
  border-radius: 10px; cursor: crosshair; display: block;
}}
.status-bar {{
  height: 26px; flex: 0 0 26px; background: var(--chrome);
  backdrop-filter: var(--glass-blur); -webkit-backdrop-filter: var(--glass-blur);
  border: 1px solid var(--border); border-radius: 10px;
  box-shadow: var(--specular);
  padding: 0 12px; display: flex; align-items: center; justify-content: space-between;
  font-size: 11px; color: var(--muted);
}}
@media (prefers-reduced-motion: reduce) {{
  *, *::before, *::after {{ animation: none !important; transition: none !important; scroll-behavior: auto !important; }}
}}
</style>
</head>
<body>
<div class="studio">
  <header class="ribbon">
    <div class="brand">
      {logo}
      <input id="doc-name" class="doc-name" value="Untitled Document.pdf" aria-label="Document name">
    </div>
    <button type="button" class="tb primary" data-cmd="pdf_open_dialog" title="Open PDF file">
      <svg viewBox="0 0 24 24"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>
      Open
    </button>
    <input id="pdf-file-fallback" type="file" accept="application/pdf,.pdf" style="display:none;">
    <button type="button" class="tb" id="btn-export" title="Export annotated PDF">
      <svg viewBox="0 0 24 24"><path d="M12 3v12m0 0-4-4m4 4 4-4M4 19h16"/></svg>
      Export PDF
    </button>
    <button type="button" class="tb" id="btn-print" title="Print document">
      <svg viewBox="0 0 24 24"><path d="M6 9V3h12v6M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v7H6z"/></svg>
    </button>
    <div class="sep"></div>
    <button type="button" class="tb" id="btn-toggle-left" title="Toggle Pages rail">
      <svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></svg>
    </button>
    <span class="page-pill" id="page-ind">1 / 1</span>
    <div class="sep"></div>
    <button type="button" class="tb active" data-tool="hand" title="Pan / Scroll">
      <svg viewBox="0 0 24 24"><path d="M12 3v8M8 5v6m8-4v6m-4-2V7a2 2 0 1 1 4 0v6c0 4.5-2.5 8-6 8s-6-2.5-6-6v-3a1.5 1.5 0 0 1 3 0"/></svg>
    </button>
    <button type="button" class="tb" data-tool="pen" title="Freehand Pen">
      <svg viewBox="0 0 24 24"><path d="M12 20h9M16.5 3.5a2.1 2.1 0 1 1 3 3L7 19l-4 1 1-4z"/></svg>
    </button>
    <button type="button" class="tb" data-tool="highlight" title="Highlighter">
      <svg viewBox="0 0 24 24"><path d="m9 11-6 6v3h3l6-6m2-2 5-5-3-3-5 5zM4 20h16"/></svg>
    </button>
    <button type="button" class="tb" data-tool="underline" title="Underline">
      <svg viewBox="0 0 24 24"><path d="M6 4v7a6 6 0 0 0 12 0V4M4 20h16"/></svg>
    </button>
    <button type="button" class="tb" data-tool="strike" title="Strikethrough">
      <svg viewBox="0 0 24 24"><path d="M4 12h16M7 7a4 4 0 0 1 8-1c0 2-2 3-3 3m-4 8a4 4 0 0 0 8 1"/></svg>
    </button>
    <button type="button" class="tb" data-tool="eraser" title="Eraser">
      <svg viewBox="0 0 24 24"><path d="m7 21-4.3-4.3a2 2 0 0 1 0-2.8L13 3.6a2 2 0 0 1 2.8 0L21 8.8a2 2 0 0 1 0 2.8L11.6 21zM13 21h8"/></svg>
    </button>
    <div class="sep"></div>
    <button type="button" class="tb" data-tool="text" title="Insert Text Box">
      <svg viewBox="0 0 24 24"><path d="M4 7V4h16v3M9 20h6M12 4v16"/></svg>
    </button>
    <button type="button" class="tb" data-tool="note" title="Sticky Note">
      <svg viewBox="0 0 24 24"><path d="M4 4h16v11l-5 5H4zM15 20v-5h5"/></svg>
    </button>
    <button type="button" class="tb" id="btn-sign-modal" title="Signature Studio">
      <svg viewBox="0 0 24 24"><path d="M3 17c3-4 4-8 6-8s1 7 3 7 3-5 5-5 1 4 4 2M3 20h18"/></svg>
    </button>
    <button type="button" class="tb" data-tool="stamp" title="Date / Approved Stamp">
      <svg viewBox="0 0 24 24"><path d="M5 17h14v3H5zM8 17v-3a4 4 0 0 1 8 0v3M12 4a2 2 0 1 0 0 4 2 2 0 0 0 0-4z"/></svg>
    </button>
    <button type="button" class="tb" data-tool="whiteout" title="Whiteout Cover">
      <svg viewBox="0 0 24 24"><rect x="4" y="6" width="16" height="12" rx="2"/></svg>
    </button>
    <div class="sep"></div>
    <button type="button" class="tb" data-tool="rect" title="Rectangle">
      <svg viewBox="0 0 24 24"><rect x="4" y="5" width="16" height="14" rx="1.5"/></svg>
    </button>
    <button type="button" class="tb" data-tool="ellipse" title="Ellipse">
      <svg viewBox="0 0 24 24"><ellipse cx="12" cy="12" rx="8" ry="6"/></svg>
    </button>
    <button type="button" class="tb" data-tool="line" title="Line">
      <svg viewBox="0 0 24 24"><path d="M5 19 19 5"/></svg>
    </button>
    <button type="button" class="tb" data-tool="arrow" title="Arrow">
      <svg viewBox="0 0 24 24"><path d="M5 19 19 5M11 5h8v8"/></svg>
    </button>
    <button type="button" class="tb" data-tool="redact" title="Permanent Redact">
      <svg viewBox="0 0 24 24"><rect x="3" y="6" width="18" height="12" rx="2" fill="currentColor" opacity="0.75"/></svg>
    </button>
    <div class="sep"></div>
    <button type="button" class="tb" id="btn-zout" title="Zoom out">−</button>
    <span class="page-pill" id="zoom-lbl">100%</span>
    <button type="button" class="tb" id="btn-zin" title="Zoom in">+</button>
    <button type="button" class="tb" id="btn-rot" title="Rotate 90°">
      <svg viewBox="0 0 24 24"><path d="M21 12a9 9 0 1 1-3-6.7L21 8M21 3v5h-5"/></svg>
    </button>
    <button type="button" class="tb" id="btn-find" title="Find text (Ctrl+F)">
      <svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>
    </button>
    <button type="button" class="tb" id="btn-dark" title="Dark Paper reading mode">
      <svg viewBox="0 0 24 24"><path d="M20 14.5A8 8 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z"/></svg>
    </button>
    <button type="button" class="tb" id="btn-undo" title="Undo (Ctrl+Z)">
      <svg viewBox="0 0 24 24"><path d="M9 14 4 9l5-5M4 9h11a5 5 0 0 1 0 10h-2"/></svg>
    </button>
    <button type="button" class="tb" id="btn-redo" title="Redo (Ctrl+Y)">
      <svg viewBox="0 0 24 24"><path d="m15 14 5-5-5-5M20 9H9a5 5 0 0 0 0 10h2"/></svg>
    </button>
    <button type="button" class="tb" id="btn-toggle-right" title="Toggle Inspector">
      <svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16"/></svg>
    </button>
  </header>

  <div class="find-bar" id="find-bar">
    <input id="find-inp" placeholder="Find in PDF...">
    <span id="find-res" class="page-pill">0</span>
    <button type="button" class="tb" id="find-prev">‹</button>
    <button type="button" class="tb" id="find-next">›</button>
    <button type="button" class="tb" id="find-close">×</button>
  </div>

  <div class="work">
    <aside class="rail-l" id="rail-l">
      <div class="rail-hdr">
        <span>Pages</span>
        <button type="button" class="tb" id="btn-add-page" style="height:22px;padding:0 6px;">+ Page</button>
      </div>
      <div class="thumb-list" id="thumb-list"></div>
    </aside>

    <main class="stage" id="stage"></main>

    <aside class="rail-r" id="rail-r">
      <div class="rail-hdr"><span>Inspector</span></div>
      <section class="insp-sec">
        <p class="insp-title">Style</p>
        <div class="swatches" id="swatches"></div>
        <div class="prop-row"><span>Custom</span><input type="color" id="prop-color" value="#2563EB" style="width:44px;height:24px;border:1px solid var(--border);border-radius:6px;background:transparent;"></div>
        <div class="prop-row"><span>Size <b id="lbl-size">3</b></span><input type="range" id="prop-size" min="1" max="28" value="3"></div>
        <div class="prop-row"><span>Opacity <b id="lbl-op">100%</b></span><input type="range" id="prop-op" min="15" max="100" value="100"></div>
        <div class="prop-row">
          <span>Font</span>
          <select id="prop-font" style="border:1px solid var(--border);background:var(--chrome-2);color:var(--ink);border-radius:6px;padding:3px 6px;">
            <option value="sans-serif">Sans</option>
            <option value="Georgia, serif">Serif</option>
            <option value="Consolas, monospace">Mono</option>
          </select>
        </div>
        <div class="prop-row"><span>Fill Shapes</span><input type="checkbox" id="prop-fill"></div>
      </section>
      <section class="insp-sec">
        <p class="insp-title">Saved Signatures</p>
        <div id="sig-list" style="display:flex;flex-direction:column;gap:6px;"></div>
        <button type="button" class="tb" id="btn-new-sig" style="width:100%;margin-top:6px;border-color:var(--border);">+ Create Signature</button>
      </section>
      <section class="insp-sec" style="border-bottom:0;flex:1;">
        <p class="insp-title">Annotations (<span id="ann-cnt">0</span>)</p>
        <div id="ann-list"></div>
      </section>
    </aside>
  </div>

  <footer class="status-bar">
    <span id="status-msg">Vane PDF Studio ready. Click Open to edit any PDF or annotate this blank sheet.</span>
    <span>Adobe-compatible PDF 1.4 Export · Ctrl+F Find · Ctrl+Z Undo</span>
  </footer>
</div>

<div class="modal-bg" id="sig-modal">
  <div class="modal">
    <h3 style="margin:0 0 8px;font-size:15px;">Signature Studio</h3>
    <div style="display:flex;gap:6px;margin-bottom:8px;">
      <button type="button" class="tb active" id="sig-tab-draw">Draw</button>
      <button type="button" class="tb" id="sig-tab-type">Type</button>
      <input id="sig-type-inp" placeholder="Type full name..." style="flex:1;display:none;border:1px solid var(--border);border-radius:8px;padding:4px 8px;">
    </div>
    <canvas id="sig-pad" width="408" height="150"></canvas>
    <div style="display:flex;justify-content:flex-end;gap:8px;margin-top:10px;">
      <button type="button" class="tb" id="sig-clear">Clear</button>
      <button type="button" class="tb" id="sig-cancel">Cancel</button>
      <button type="button" class="tb primary" id="sig-save">Save &amp; Place</button>
    </div>
  </div>
</div>

<script>
(function(){{
  const COLORS = ["#111827","#2563EB","#DC2626","#16A34A","#F59E0B","#7C3AED","#EC4899","#FFFFFF"];
  let tool = "hand", color = "#2563EB", size = 3, opacity = 1.0, fontFam = "sans-serif", fillShape = false;
  let zoom = 1.0, activePage = 0, darkPaper = false;
  let pages = []; // {{ w, h, rot, pdfCanvas, ops, redo, text }}
  let savedSigs = [];
  let activeSigData = null;
  let drawing = null;
  let panning = null;
  let statusEl = document.getElementById("status-msg");
  let stage = document.getElementById("stage");
  let thumbList = document.getElementById("thumb-list");

  function closeInlineEditor() {{
    document.querySelectorAll(".inline-pdf-inp").forEach(function(el) {{ el.remove(); }});
  }}
  function openInlineEditor(shell, idx, p, kind) {{
    closeInlineEditor();
    const inp = document.createElement("input");
    inp.type = "text";
    inp.className = "inline-pdf-inp";
    inp.placeholder = kind === "note" ? "Type note & press Enter..." : "Type text & press Enter...";
    const rect = shell.getBoundingClientRect();
    const pg = pages[idx];
    inp.style.left = Math.max(8, Math.min(rect.width - 190, p.x * (rect.width / pg.w))) + "px";
    inp.style.top = Math.max(8, Math.min(rect.height - 40, p.y * (rect.height / pg.h) - 16)) + "px";
    shell.appendChild(inp);
    setTimeout(function() {{ inp.focus(); }}, 10);
    let done = false;
    function commit() {{
      if (done) return;
      done = true;
      const txt = inp.value.trim();
      inp.remove();
      if (txt) {{
        pg.ops.push({{ tool: kind, x: p.x, y: p.y, text: txt, color, size, opacity, font: fontFam }});
        pg.redo = [];
        renderPageOps(idx);
        renderInspectorList();
      }}
    }}
    inp.addEventListener("keydown", function(ev) {{
      if (ev.key === "Enter") {{ ev.preventDefault(); commit(); }}
      else if (ev.key === "Escape") {{ done = true; inp.remove(); }}
    }});
    inp.addEventListener("blur", commit);
  }}
  window.addEventListener("pointerup", function() {{
    if (drawing) {{ drawing = null; renderInspectorList(); }}
    if (panning) {{ panning = null; stage.style.cursor = ""; }}
  }});
  window.addEventListener("pointermove", function(ev) {{
    if (!panning) return;
    stage.scrollLeft = panning.sl - (ev.clientX - panning.x);
    stage.scrollTop = panning.st - (ev.clientY - panning.y);
  }});
  stage.addEventListener("wheel", function(ev) {{
    if (ev.ctrlKey) {{
      ev.preventDefault();
      zoom = Math.max(0.45, Math.min(2.4, zoom + (ev.deltaY < 0 ? 0.12 : -0.12)));
      renderAll();
    }}
  }}, {{ passive: false }});
  stage.addEventListener("dragover", function(ev) {{ ev.preventDefault(); stage.classList.add("drag-over"); }});
  stage.addEventListener("dragleave", function() {{ stage.classList.remove("drag-over"); }});
  stage.addEventListener("drop", function(ev) {{
    ev.preventDefault();
    stage.classList.remove("drag-over");
    const f = ev.dataTransfer && ev.dataTransfer.files ? ev.dataTransfer.files[0] : null;
    if (f && f.name.toLowerCase().endsWith(".pdf")) {{
      const rd = new FileReader();
      rd.onload = function() {{
        const s = String(rd.result || "");
        const b64 = s.includes(",") ? s.split(",")[1] : s;
        window.__vaneLoadPdf(f.name, b64);
      }};
      rd.readAsDataURL(f);
    }}
  }});
  const fileFb = document.getElementById("pdf-file-fallback");
  if (fileFb) {{
    fileFb.addEventListener("change", function() {{
      const f = fileFb.files && fileFb.files[0];
      if (!f) return;
      const rd = new FileReader();
      rd.onload = function() {{
        const s = String(rd.result || "");
        window.__vaneLoadPdf(f.name, s.includes(",") ? s.split(",")[1] : s);
      }};
      rd.readAsDataURL(f);
    }});
  }}

  function setStatus(s) {{ statusEl.textContent = s; }}
  function mkBlankPage(w, h) {{
    return {{ w: w || 794, h: h || 1028, rot: 0, bg: null, ops: [], redo: [], text: "" }};
  }}
  pages.push(mkBlankPage(794, 1028));

  // Swatches
  const swRoot = document.getElementById("swatches");
  COLORS.forEach(function(hex) {{
    const d = document.createElement("button");
    d.type = "button";
    d.className = "sw" + (hex === color ? " active" : "");
    d.style.background = hex;
    if (hex === "#FFFFFF") d.style.boxShadow = "inset 0 0 0 1px #CBD5E1";
    d.addEventListener("click", function() {{
      color = hex;
      document.getElementById("prop-color").value = hex;
      swRoot.querySelectorAll(".sw").forEach(function(x) {{ x.classList.toggle("active", x === d); }});
    }});
    swRoot.appendChild(d);
  }});
  document.getElementById("prop-color").addEventListener("input", function(e) {{ color = e.target.value; }});
  document.getElementById("prop-size").addEventListener("input", function(e) {{ size = Number(e.target.value); document.getElementById("lbl-size").textContent = size; }});
  document.getElementById("prop-op").addEventListener("input", function(e) {{ opacity = Number(e.target.value)/100; document.getElementById("lbl-op").textContent = e.target.value + "%"; }});
  document.getElementById("prop-font").addEventListener("change", function(e) {{ fontFam = e.target.value; }});
  document.getElementById("prop-fill").addEventListener("change", function(e) {{ fillShape = e.target.checked; }});

  document.querySelectorAll("[data-cmd]").forEach(function(b) {{
    b.addEventListener("click", function() {{
      if (window.ipc && window.ipc.postMessage) window.ipc.postMessage("vane_cmd:" + b.getAttribute("data-cmd"));
    }});
  }});
  document.querySelectorAll("[data-tool]").forEach(function(b) {{
    b.addEventListener("click", function() {{
      tool = b.getAttribute("data-tool");
      document.querySelectorAll("[data-tool]").forEach(function(x) {{ x.classList.toggle("active", x === b); }});
      renderAll();
    }});
  }});

  function drawOp(ctx, op) {{
    ctx.save();
    ctx.globalAlpha = op.tool === "highlight" ? Math.min(op.opacity, 0.32) : op.opacity;
    ctx.strokeStyle = op.color;
    ctx.fillStyle = op.color;
    ctx.lineWidth = op.tool === "highlight" ? op.size * 5 : op.size;
    ctx.lineCap = "round"; ctx.lineJoin = "round";
    if (op.tool === "pen" || op.tool === "highlight") {{
      ctx.beginPath();
      op.pts.forEach(function(p, i) {{ if (i === 0) ctx.moveTo(p.x, p.y); else ctx.lineTo(p.x, p.y); }});
      ctx.stroke();
    }} else if (op.tool === "underline") {{
      ctx.beginPath(); ctx.moveTo(op.x, op.y); ctx.lineTo(op.x2, op.y); ctx.stroke();
    }} else if (op.tool === "strike") {{
      ctx.beginPath(); ctx.moveTo(op.x, op.y); ctx.lineTo(op.x2, op.y); ctx.stroke();
    }} else if (op.tool === "line") {{
      ctx.beginPath(); ctx.moveTo(op.x, op.y); ctx.lineTo(op.x2, op.y2); ctx.stroke();
    }} else if (op.tool === "arrow") {{
      ctx.beginPath(); ctx.moveTo(op.x, op.y); ctx.lineTo(op.x2, op.y2); ctx.stroke();
      const a = Math.atan2(op.y2 - op.y, op.x2 - op.x);
      ctx.beginPath();
      ctx.moveTo(op.x2, op.y2); ctx.lineTo(op.x2 - 12*Math.cos(a-0.42), op.y2 - 12*Math.sin(a-0.42));
      ctx.moveTo(op.x2, op.y2); ctx.lineTo(op.x2 - 12*Math.cos(a+0.42), op.y2 - 12*Math.sin(a+0.42));
      ctx.stroke();
    }} else if (op.tool === "rect") {{
      if (op.fill) ctx.fillRect(op.x, op.y, op.w, op.h);
      else ctx.strokeRect(op.x, op.y, op.w, op.h);
    }} else if (op.tool === "ellipse") {{
      ctx.beginPath();
      ctx.ellipse(op.x + op.w/2, op.y + op.h/2, Math.abs(op.w/2), Math.abs(op.h/2), 0, 0, Math.PI*2);
      if (op.fill) ctx.fill(); else ctx.stroke();
    }} else if (op.tool === "redact") {{
      ctx.globalAlpha = 1; ctx.fillStyle = "#0A0C10"; ctx.fillRect(op.x, op.y, op.w, op.h);
    }} else if (op.tool === "whiteout") {{
      ctx.globalAlpha = 1; ctx.fillStyle = "#FFFFFF"; ctx.fillRect(op.x, op.y, op.w, op.h);
    }} else if (op.tool === "text") {{
      ctx.font = "600 " + (12 + op.size * 1.4) + "px " + (op.font || "sans-serif");
      ctx.fillText(op.text, op.x, op.y);
    }} else if (op.tool === "note") {{
      ctx.globalAlpha = 0.96; ctx.fillStyle = "#FEF08A"; ctx.fillRect(op.x, op.y, 148, 56);
      ctx.strokeStyle = "#CA8A04"; ctx.lineWidth = 1.2; ctx.strokeRect(op.x, op.y, 148, 56);
      ctx.fillStyle = "#1E293B"; ctx.font = "500 11px sans-serif";
      ctx.fillText((op.text || "Note").slice(0, 26), op.x + 8, op.y + 22);
      ctx.fillText((op.text || "").slice(26, 52), op.x + 8, op.y + 38);
    }} else if (op.tool === "stamp") {{
      ctx.globalAlpha = 0.92; ctx.strokeStyle = op.color; ctx.lineWidth = 2.2;
      ctx.strokeRect(op.x, op.y, 154, 34);
      ctx.font = "700 12px sans-serif"; ctx.fillText(op.text, op.x + 10, op.y + 21);
    }} else if (op.tool === "sig" && op.img) {{
      ctx.drawImage(op.img, op.x, op.y, op.w || 180, op.h || 66);
    }}
    ctx.restore();
  }}

  function renderPageOps(idx) {{
    const cv = document.getElementById("ann-" + idx);
    if (!cv) return;
    const ctx = cv.getContext("2d");
    ctx.clearRect(0, 0, cv.width, cv.height);
    pages[idx].ops.forEach(function(op) {{ drawOp(ctx, op); }});
  }}

  function renderInspectorList() {{
    const list = document.getElementById("ann-list");
    list.innerHTML = "";
    let total = 0;
    pages.forEach(function(pg, pi) {{
      pg.ops.forEach(function(op, oi) {{
        total++;
        const div = document.createElement("div");
        div.className = "comment-item";
        div.innerHTML = "<strong><span>P" + (pi + 1) + " · " + op.tool.toUpperCase() + "</span><span style='color:#DC2626;' data-del='1'>×</span></strong><span>" + String(op.text || "Markup").slice(0, 40) + "</span>";
        div.addEventListener("click", function(ev) {{
          if (ev.target && ev.target.getAttribute("data-del")) {{
            pg.ops.splice(oi, 1); renderPageOps(pi); renderInspectorList(); return;
          }}
          activePage = pi;
          const el = document.getElementById("pg-" + pi);
          if (el) el.scrollIntoView({{ behavior: "smooth", block: "center" }});
        }});
        list.appendChild(div);
      }});
    }});
    document.getElementById("ann-cnt").textContent = String(total);
  }}

  function renderThumbs() {{
    thumbList.innerHTML = "";
    pages.forEach(function(pg, i) {{
      const card = document.createElement("div");
      card.className = "thumb-card" + (i === activePage ? " active" : "");
      const tcv = document.createElement("canvas");
      tcv.width = 148; tcv.height = Math.round(148 * (pg.h / pg.w));
      const tctx = tcv.getContext("2d");
      tctx.fillStyle = "#FFFFFF"; tctx.fillRect(0, 0, tcv.width, tcv.height);
      if (pg.bg) tctx.drawImage(pg.bg, 0, 0, tcv.width, tcv.height);
      card.appendChild(tcv);
      const foot = document.createElement("div");
      foot.className = "thumb-foot";
      foot.innerHTML = "<span>Page " + (i + 1) + "</span><span class='thumb-acts'><button data-a='up'>↑</button><button data-a='dn'>↓</button><button data-a='del'>×</button></span>";
      foot.addEventListener("click", function(ev) {{
        const a = ev.target && ev.target.getAttribute ? ev.target.getAttribute("data-a") : null;
        if (!a) return;
        ev.stopPropagation();
        if (a === "up" && i > 0) {{ const t = pages[i-1]; pages[i-1] = pages[i]; pages[i] = t; renderAll(); }}
        else if (a === "dn" && i + 1 < pages.length) {{ const t = pages[i+1]; pages[i+1] = pages[i]; pages[i] = t; renderAll(); }}
        else if (a === "del" && pages.length > 1) {{ pages.splice(i, 1); activePage = Math.max(0, Math.min(activePage, pages.length-1)); renderAll(); }}
      }});
      card.appendChild(foot);
      card.addEventListener("click", function() {{
        activePage = i;
        document.getElementById("pg-" + i).scrollIntoView({{ behavior: "smooth", block: "start" }});
        renderThumbs();
      }});
      thumbList.appendChild(card);
    }});
    document.getElementById("page-ind").textContent = (activePage + 1) + " / " + pages.length;
  }}

  function attachCanvasEvents(cv, idx) {{
    function pt(ev) {{
      const r = cv.getBoundingClientRect();
      return {{ x: (ev.clientX - r.left) * (cv.width / r.width), y: (ev.clientY - r.top) * (cv.height / r.height) }};
    }}
    cv.addEventListener("pointerdown", function(ev) {{
      activePage = idx;
      if (tool === "hand") {{
        panning = {{ x: ev.clientX, y: ev.clientY, sl: stage.scrollLeft, st: stage.scrollTop }};
        stage.style.cursor = "grabbing";
        return;
      }}
      const p = pt(ev);
      const pg = pages[idx];
      if (tool === "eraser") {{
        pg.ops = pg.ops.filter(function(op) {{
          if (op.pts) return !op.pts.some(function(q) {{ return Math.hypot(q.x - p.x, q.y - p.y) < 18; }});
          const ox = op.x || 0, oy = op.y || 0;
          return Math.hypot(ox - p.x, oy - p.y) > 48;
        }});
        renderPageOps(idx); renderInspectorList(); return;
      }}
      if (tool === "text" || tool === "note") {{
        const shell = document.getElementById("pg-" + idx);
        if (shell) openInlineEditor(shell, idx, p, tool);
        return;
      }}
      if (tool === "stamp") {{
        const d = new Date().toLocaleDateString();
        pg.ops.push({{ tool: "stamp", x: p.x, y: p.y, text: "APPROVED · " + d, color, size, opacity }});
        pg.redo = []; renderPageOps(idx); renderInspectorList(); return;
      }}
      if (tool === "sig" && activeSigData) {{
        const img = new Image();
        img.onload = function() {{
          pg.ops.push({{ tool: "sig", x: p.x - 90, y: p.y - 33, w: 180, h: 66, img, opacity, text: "Signature" }});
          pg.redo = []; renderPageOps(idx); renderInspectorList();
        }};
        img.src = activeSigData;
        return;
      }}
      const op = (tool === "pen" || tool === "highlight")
        ? {{ tool, color, size, opacity, pts: [p] }}
        : {{ tool, color, size, opacity, fill: fillShape, x: p.x, y: p.y, x2: p.x, y2: p.y, w: 0, h: 0 }};
      pg.ops.push(op); pg.redo = [];
      drawing = {{ idx, op, sx: p.x, sy: p.y }};
    }});
    cv.addEventListener("pointermove", function(ev) {{
      if (!drawing || drawing.idx !== idx) return;
      const p = pt(ev);
      const op = drawing.op;
      if (op.pts) op.pts.push(p);
      else if (op.tool === "line" || op.tool === "arrow" || op.tool === "underline" || op.tool === "strike") {{
        op.x2 = p.x; op.y2 = p.y;
      }} else {{
        op.w = p.x - drawing.sx; op.h = p.y - drawing.sy;
      }}
      renderPageOps(idx);
    }});
  }}

  function renderAll() {{
    stage.innerHTML = "";
    stage.classList.toggle("dark-paper", darkPaper);
    pages.forEach(function(pg, i) {{
      const sh = document.createElement("div");
      sh.className = "page-shell";
      sh.id = "pg-" + i;
      const dw = Math.round(pg.w * zoom);
      const dh = Math.round(pg.h * zoom);
      sh.style.width = dw + "px";
      sh.style.height = dh + "px";
      sh.style.transform = pg.rot ? ("rotate(" + pg.rot + "deg)") : "";
      const bgCv = document.createElement("canvas");
      bgCv.className = "pdf-layer";
      bgCv.width = pg.w; bgCv.height = pg.h;
      const bctx = bgCv.getContext("2d");
      bctx.fillStyle = "#FFFFFF"; bctx.fillRect(0, 0, pg.w, pg.h);
      if (pg.bg) bctx.drawImage(pg.bg, 0, 0, pg.w, pg.h);
      sh.appendChild(bgCv);
      const annCv = document.createElement("canvas");
      annCv.className = "ann-layer";
      annCv.id = "ann-" + i;
      annCv.width = pg.w; annCv.height = pg.h;
      annCv.style.cursor = tool === "hand" ? "grab" : (tool === "text" ? "text" : "crosshair");
      attachCanvasEvents(annCv, i);
      sh.appendChild(annCv);
      const badge = document.createElement("span");
      badge.className = "page-badge";
      badge.textContent = "Page " + (i + 1);
      sh.appendChild(badge);
      stage.appendChild(sh);
      renderPageOps(i);
    }});
    document.getElementById("zoom-lbl").textContent = Math.round(zoom * 100) + "%";
    renderThumbs();
    renderInspectorList();
  }}

  // Ribbon actions
  document.getElementById("btn-toggle-left").addEventListener("click", function() {{ document.getElementById("rail-l").classList.toggle("collapsed"); }});
  document.getElementById("btn-toggle-right").addEventListener("click", function() {{ document.getElementById("rail-r").classList.toggle("collapsed"); }});
  document.getElementById("btn-add-page").addEventListener("click", function() {{ pages.push(mkBlankPage(794, 1028)); activePage = pages.length - 1; renderAll(); }});
  document.getElementById("btn-zin").addEventListener("click", function() {{ zoom = Math.min(2.4, zoom + 0.15); renderAll(); }});
  document.getElementById("btn-zout").addEventListener("click", function() {{ zoom = Math.max(0.45, zoom - 0.15); renderAll(); }});
  document.getElementById("btn-rot").addEventListener("click", function() {{ pages[activePage].rot = (pages[activePage].rot + 90) % 360; renderAll(); }});
  document.getElementById("btn-dark").addEventListener("click", function() {{ darkPaper = !darkPaper; stage.classList.toggle("dark-paper", darkPaper); }});
  document.getElementById("btn-print").addEventListener("click", function() {{ window.print(); }});
  document.getElementById("btn-undo").addEventListener("click", function() {{
    const pg = pages[activePage];
    if (pg && pg.ops.length) {{ pg.redo.push(pg.ops.pop()); renderPageOps(activePage); renderInspectorList(); }}
  }});
  document.getElementById("btn-redo").addEventListener("click", function() {{
    const pg = pages[activePage];
    if (pg && pg.redo.length) {{ pg.ops.push(pg.redo.pop()); renderPageOps(activePage); renderInspectorList(); }}
  }});

  // Find bar
  const findBar = document.getElementById("find-bar");
  const findInp = document.getElementById("find-inp");
  document.getElementById("btn-find").addEventListener("click", function() {{ findBar.classList.toggle("open"); if (findBar.classList.contains("open")) findInp.focus(); }});
  document.getElementById("find-close").addEventListener("click", function() {{ findBar.classList.remove("open"); }});
  findInp.addEventListener("input", function() {{
    const q = findInp.value.trim().toLowerCase();
    if (!q) {{ document.getElementById("find-res").textContent = "0"; return; }}
    const hits = [];
    pages.forEach(function(pg, i) {{ if ((pg.text || "").toLowerCase().includes(q)) hits.push(i); }});
    document.getElementById("find-res").textContent = hits.length + " pg";
    if (hits.length) {{ activePage = hits[0]; document.getElementById("pg-" + hits[0]).scrollIntoView({{ behavior: "smooth" }}); }}
  }});
  document.addEventListener("keydown", function(ev) {{
    if (ev.ctrlKey && (ev.key === "f" || ev.key === "F")) {{ ev.preventDefault(); findBar.classList.add("open"); findInp.focus(); }}
    else if (ev.ctrlKey && (ev.key === "z" || ev.key === "Z")) {{ ev.preventDefault(); document.getElementById("btn-undo").click(); }}
    else if (ev.ctrlKey && (ev.key === "y" || ev.key === "Y")) {{ ev.preventDefault(); document.getElementById("btn-redo").click(); }}
  }});

  // Signature Studio Modal
  const sigModal = document.getElementById("sig-modal");
  const sigPad = document.getElementById("sig-pad");
  const sigCtx = sigPad.getContext("2d");
  const sigType = document.getElementById("sig-type-inp");
  let sigDraw = false, sigMode = "draw";
  function openSig() {{ sigModal.classList.add("open"); sigCtx.clearRect(0,0,sigPad.width,sigPad.height); }}
  document.getElementById("btn-sign-modal").addEventListener("click", openSig);
  document.getElementById("btn-new-sig").addEventListener("click", openSig);
  document.getElementById("sig-cancel").addEventListener("click", function() {{ sigModal.classList.remove("open"); }});
  document.getElementById("sig-clear").addEventListener("click", function() {{ sigCtx.clearRect(0,0,sigPad.width,sigPad.height); sigType.value = ""; }});
  document.getElementById("sig-tab-draw").addEventListener("click", function() {{ sigMode = "draw"; sigType.style.display = "none"; sigPad.style.display = "block"; }});
  document.getElementById("sig-tab-type").addEventListener("click", function() {{ sigMode = "type"; sigType.style.display = "block"; sigPad.style.display = "block"; }});
  sigType.addEventListener("input", function() {{
    sigCtx.clearRect(0,0,sigPad.width,sigPad.height);
    sigCtx.fillStyle = "#111827"; sigCtx.font = "italic 44px Georgia, cursive";
    sigCtx.fillText(sigType.value, 24, 92);
  }});
  sigPad.addEventListener("pointerdown", function(e) {{
    if (sigMode !== "draw") return;
    sigDraw = true; const r = sigPad.getBoundingClientRect();
    sigCtx.beginPath(); sigCtx.strokeStyle = "#111827"; sigCtx.lineWidth = 2.8; sigCtx.lineCap = "round";
    sigCtx.moveTo((e.clientX-r.left)*(sigPad.width/r.width), (e.clientY-r.top)*(sigPad.height/r.height));
  }});
  sigPad.addEventListener("pointermove", function(e) {{
    if (!sigDraw) return; const r = sigPad.getBoundingClientRect();
    sigCtx.lineTo((e.clientX-r.left)*(sigPad.width/r.width), (e.clientY-r.top)*(sigPad.height/r.height));
    sigCtx.stroke();
  }});
  window.addEventListener("pointerup", function() {{ sigDraw = false; }});
  document.getElementById("sig-save").addEventListener("click", function() {{
    const url = sigPad.toDataURL("image/png");
    savedSigs.push(url);
    activeSigData = url;
    tool = "sig";
    sigModal.classList.remove("open");
    const list = document.getElementById("sig-list");
    list.innerHTML = "";
    savedSigs.forEach(function(u, i) {{
      const btn = document.createElement("button");
      btn.type = "button"; btn.className = "tb"; btn.style.height = "38px"; btn.style.borderColor = "var(--border)";
      btn.innerHTML = "<img src='" + u + "' style='height:28px;max-width:160px;object-fit:contain;'>";
      btn.addEventListener("click", function() {{ activeSigData = u; tool = "sig"; setStatus("Signature #" + (i+1) + " ready. Click on any page to place."); }});
      list.appendChild(btn);
    }});
    setStatus("Signature saved. Click anywhere on a page to place it.");
  }});

  // Real Multi-Page PDF 1.4 Binary Exporter
  document.getElementById("btn-export").addEventListener("click", function() {{
    const objs = [];
    const pageRefs = [];
    objs.push(""); // 1: Catalog
    objs.push(""); // 2: Pages
    pages.forEach(function(pg, idx) {{
      const rot = (pg.rot || 0) % 360;
      const swap = rot === 90 || rot === 270;
      const tmp = document.createElement("canvas");
      tmp.width = swap ? pg.h : pg.w;
      tmp.height = swap ? pg.w : pg.h;
      const tctx = tmp.getContext("2d");
      tctx.fillStyle = "#FFFFFF";
      tctx.fillRect(0, 0, tmp.width, tmp.height);
      tctx.save();
      if (rot === 90) {{ tctx.translate(tmp.width, 0); tctx.rotate(Math.PI / 2); }}
      else if (rot === 180) {{ tctx.translate(tmp.width, tmp.height); tctx.rotate(Math.PI); }}
      else if (rot === 270) {{ tctx.translate(0, tmp.height); tctx.rotate(-Math.PI / 2); }}
      if (pg.bg) tctx.drawImage(pg.bg, 0, 0, pg.w, pg.h);
      pg.ops.forEach(function(op) {{ drawOp(tctx, op); }});
      tctx.restore();
      const jpg = atob(tmp.toDataURL("image/jpeg", 0.90).split(",")[1]);
      const imgNum = objs.length + 1;
      objs.push(imgNum + " 0 obj << /Type /XObject /Subtype /Image /Width " + tmp.width + " /Height " + tmp.height + " /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length " + jpg.length + " >> stream\n" + jpg + "\nendstream endobj\n");
      const ctNum = objs.length + 1;
      const ptW = 612, ptH = Math.round(612 * (tmp.height / tmp.width));
      const cmd = "q " + ptW + " 0 0 " + ptH + " 0 0 cm /Im0 Do Q\n";
      objs.push(ctNum + " 0 obj << /Length " + cmd.length + " >> stream\n" + cmd + "endstream endobj\n");
      const pgNum = objs.length + 1;
      pageRefs.push(pgNum + " 0 R");
      objs.push(pgNum + " 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 " + ptW + " " + ptH + "] /Resources << /XObject << /Im0 " + imgNum + " 0 R >> >> /Contents " + ctNum + " 0 R >> endobj\n");
    }});
    objs[0] = "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n";
    objs[1] = "2 0 obj << /Type /Pages /Kids [" + pageRefs.join(" ") + "] /Count " + pageRefs.length + " >> endobj\n";
    let pdf = "%PDF-1.4\n";
    const offs = [0];
    objs.forEach(function(o) {{ offs.push(pdf.length); pdf += o; }});
    const xref = pdf.length;
    pdf += "xref\n0 " + (objs.length + 1) + "\n0000000000 65535 f \n";
    for (let i = 1; i <= objs.length; i++) pdf += String(offs[i]).padStart(10, "0") + " 00000 n \n";
    pdf += "trailer << /Size " + (objs.length + 1) + " /Root 1 0 R >>\nstartxref\n" + xref + "\n%%EOF";
    const fname = (document.getElementById("doc-name").value || "document.pdf").trim();
    const outBytes = new Uint8Array(pdf.length);
    for (let i = 0; i < pdf.length; i++) outBytes[i] = pdf.charCodeAt(i) & 0xff;
    let binStr = "";
    const CHUNK = 32768;
    for (let i = 0; i < outBytes.length; i += CHUNK) {{
      binStr += String.fromCharCode.apply(null, outBytes.subarray(i, i + CHUNK));
    }}
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage("vane_save_pdf:" + fname + "|" + btoa(binStr));
      setStatus("Exported " + pages.length + "-page PDF: " + fname);
    }}
  }});

  // Native PDF Loader via pdf.js (multi-page crisp HiDPI canvas)
  window.__vaneLoadPdf = async function(name, b64) {{
    document.getElementById("doc-name").value = name || "document.pdf";
    setStatus("Rendering " + name + "...");
    try {{
      const bin = atob(b64);
      const bytes = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
      if (window.pdfjsLib) {{
        const pdfDoc = await window.pdfjsLib.getDocument({{ data: bytes, disableWorker: true }}).promise;
        pages = [];
        for (let n = 1; n <= pdfDoc.numPages; n++) {{
          const page = await pdfDoc.getPage(n);
          const vp = page.getViewport({{ scale: 1.5 }});
          const bg = document.createElement("canvas");
          bg.width = Math.round(vp.width);
          bg.height = Math.round(vp.height);
          await page.render({{ canvasContext: bg.getContext("2d"), viewport: vp }}).promise;
          let txt = "";
          try {{
            const tc = await page.getTextContent();
            txt = tc.items.map(function(it) {{ return it.str; }}).join(" ");
          }} catch(_){{}}
          pages.push({{ w: bg.width, h: bg.height, rot: 0, bg, ops: [], redo: [], text: txt }});
        }}
        activePage = 0;
        renderAll();
        setStatus("Loaded " + name + " (" + pdfDoc.numPages + " page" + (pdfDoc.numPages > 1 ? "s" : "") + "). Ready to edit.");
      }} else {{
        const blobUrl = URL.createObjectURL(new Blob([bytes], {{ type: "application/pdf" }}));
        stage.innerHTML = "";
        const ifr = document.createElement("iframe");
        ifr.src = blobUrl;
        ifr.style.cssText = "width:100%;height:100%;min-height:82vh;border:0;border-radius:8px;background:#fff;box-shadow:var(--shadow);";
        stage.appendChild(ifr);
        setStatus("Opened " + name + " in native PDF viewer (offline mode: connect to enable multi-layer markup).");
      }}
    }} catch(err) {{
      setStatus("Could not render PDF: " + err);
    }}
  }};

  renderAll();
}})();
</script>
</body>
</html>"##
    );
    ("Vane PDF Studio".to_string(), html)
}

fn build_vault_page(data: &InternalPageData) -> (String, String) {
    let body = format!(
        r##"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Vane Vault</h1>
        <p class="page-sub">DPAPI-encrypted Authenticator (2FA TOTP), Passwords &amp; Wallet</p>
      </div>
    </div>
    <button type="button" class="btn-ghost" data-nav="vane://newtab">Home</button>
  </div>
  {}
  <div class="sf-card" style="padding:18px 20px;">
    <p class="row-title" style="margin:0 0 6px;">Protected by Windows DPAPI</p>
    <p class="row-sub" style="margin:0 0 12px;">Your Google Authenticator / TOTP secrets, passwords, payment cards, and crypto addresses are encrypted with your Windows account key in <code>profiles/vane_vault.dat</code>.</p>
    <div class="controls-row">
      <button type="button" class="btn-primary" data-cmd="open_settings_vault">Open Vault &amp; 2FA Authenticator</button>
      <button type="button" class="btn-ghost" data-nav="vane://settings">Settings</button>
    </div>
  </div>
</main>"##,
        vane_logo_svg(34),
        page_nav("vane://vault")
    );
    ("Vane Vault".to_string(), page_shell("Vane Vault", data, &body))
}

fn build_notes_page(data: &InternalPageData) -> (String, String) {
    let dark = data.dark_mode;
    let (bg_base, bg_ambient, bg_main, bg_side, bg_list, bg_sel, bg_elev, border, specular, shadow, ink, muted, amber, amber_soft, code_bg, callout_bg, danger) = if dark {
        (
            "#0E1013",
            "radial-gradient(860px 500px at 10% 0%, rgba(245,184,46,0.14), transparent 60%), radial-gradient(760px 460px at 90% 8%, rgba(148,163,184,0.10), transparent 62%), radial-gradient(700px 480px at 50% 100%, rgba(60,44,18,0.28), transparent 65%)",
            "rgba(28,31,36,0.92)",
            "rgba(18,20,24,0.88)",
            "rgba(22,24,29,0.86)",
            "rgba(245,184,46,0.22)",
            "rgba(37,41,48,0.94)",
            "rgba(255,255,255,0.09)",
            "inset 0 1px 0 rgba(255,255,255,0.13), inset 0 -0.5px 0 rgba(0,0,0,0.30)",
            "0 14px 36px rgba(0,0,0,0.44), 0 2px 8px rgba(0,0,0,0.22)",
            "#F4F6FA",
            "#97A0AE",
            "#F5B82E",
            "rgba(245,184,46,0.18)",
            "rgba(42,43,52,0.78)",
            "rgba(245,184,46,0.10)",
            "#F87171",
        )
    } else {
        (
            "#EFECE6",
            "radial-gradient(880px 500px at 8% 0%, rgba(245,184,46,0.20), transparent 60%), radial-gradient(780px 460px at 92% 6%, rgba(191,219,254,0.32), transparent 60%), radial-gradient(700px 500px at 50% 100%, rgba(253,230,138,0.24), transparent 64%)",
            "rgba(255,255,255,0.82)",
            "rgba(247,246,243,0.62)",
            "rgba(252,251,249,0.68)",
            "rgba(253,232,168,0.78)",
            "rgba(255,255,255,0.88)",
            "rgba(24,24,27,0.09)",
            "inset 0 1px 0 rgba(255,255,255,0.82), inset 0 -0.5px 0 rgba(24,24,27,0.04)",
            "0 12px 32px rgba(24,24,27,0.09), 0 2px 6px rgba(24,24,27,0.05)",
            "#18181B",
            "#5E5E6B",
            "#B87400",
            "rgba(201,130,0,0.14)",
            "rgba(241,242,246,0.82)",
            "rgba(201,130,0,0.08)",
            "#DC2626",
        )
    };
    let initial_json = if data.notes_json.trim().is_empty() {
        r#"{"folders":[{"id":"quick","name":"Quick Notes"},{"id":"clips","name":"Web Clips"},{"id":"personal","name":"Personal"}],"notes":[]}"#.to_string()
    } else {
        data.notes_json.replace("</script", "<\\/script")
    };
    let html = format!(
        r####"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><title>Vane Notes</title><style>
*{{box-sizing:border-box}}
html,body{{margin:0;height:100%;font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text","Segoe UI",Roboto,sans-serif;background:{bg_ambient},{bg_base};color:{ink};overflow:hidden;-webkit-font-smoothing:antialiased}}
::-webkit-scrollbar{{width:6px;height:6px}}
::-webkit-scrollbar-track{{background:transparent}}
::-webkit-scrollbar-thumb{{background:rgba(128,128,136,0.34);border-radius:999px}}
::-webkit-scrollbar-thumb:hover{{background:rgba(128,128,136,0.56)}}
button,input,select{{font-family:inherit}}
.app{{display:grid;grid-template-columns:224px 276px minmax(0,1fr);height:100vh;width:100vw;padding:8px;gap:8px;transition:grid-template-columns 180ms cubic-bezier(.2,.8,.2,1),padding 180ms ease,gap 180ms ease}}
.app.focus{{grid-template-columns:0 0 minmax(0,1fr);padding:0;gap:0}}
.app.focus .pane-folders,.app.focus .pane-list{{overflow:hidden;border:0;padding:0;opacity:0;pointer-events:none;box-shadow:none}}
.app.focus .pane-ed{{border-radius:0;border:0}}
@media(max-width:860px){{.app{{grid-template-columns:180px 214px minmax(0,1fr)}}}}
.pane-folders{{background:{bg_side};backdrop-filter:blur(22px) saturate(185%);-webkit-backdrop-filter:blur(22px) saturate(185%);border:1px solid {border};border-radius:16px;box-shadow:{specular},{shadow};display:flex;flex-direction:column;min-height:0;padding:12px 10px;overflow:hidden;transition:opacity 140ms ease}}
.brand-row{{display:flex;align-items:center;gap:9px;padding:4px 8px 12px;font-weight:700;font-size:14.5px;letter-spacing:-0.02em}}
.brand-dot{{width:24px;height:24px;border-radius:8px;background:{amber};color:#fff;display:inline-flex;align-items:center;justify-content:center;flex-shrink:0;box-shadow:inset 0 1px 0 rgba(255,255,255,0.38),0 3px 10px {amber_soft}}}
.f-sec{{font-size:11px;font-weight:700;color:{muted};text-transform:uppercase;letter-spacing:0.06em;padding:11px 9px 4px;display:flex;align-items:center;justify-content:space-between}}
.f-scroll{{flex:1;overflow-y:auto;display:flex;flex-direction:column;gap:1px;padding-right:2px}}
.f-item{{display:flex;align-items:center;justify-content:space-between;gap:6px;border:0;background:transparent;color:{ink};border-radius:9px;padding:6.5px 9px;font-size:12.6px;font-weight:500;cursor:pointer;text-align:left;width:100%;transition:background 100ms ease}}
.f-item:hover{{background:rgba(128,128,136,0.12)}}
.f-item.active{{background:{amber_soft};color:{amber};font-weight:600;box-shadow:inset 0 1px 0 rgba(255,255,255,0.28)}}
.f-left{{display:flex;align-items:center;gap:7px;min-width:0;overflow:hidden}}
.f-name{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.f-right{{display:flex;align-items:center;gap:4px;flex-shrink:0}}
.f-cnt{{font-size:11px;color:{muted};font-variant-numeric:tabular-nums}}
.f-item.active .f-cnt{{color:{amber}}}
.f-del{{border:0;background:transparent;color:{muted};width:18px;height:18px;border-radius:6px;display:none;align-items:center;justify-content:center;cursor:pointer;padding:0}}
.f-item:hover .f-del{{display:inline-flex}}
.f-del:hover{{background:rgba(220,38,38,0.14);color:{danger}}}
.tag-rail{{display:flex;flex-wrap:wrap;gap:4px;padding:4px 6px 6px}}
.tag-pill{{border:1px solid {border};background:rgba(255,255,255,0.22);color:{muted};border-radius:999px;padding:2.5px 8px;font-size:11px;font-weight:600;cursor:pointer;transition:all 100ms ease}}
.tag-pill:hover,.tag-pill.active{{border-color:{amber};color:{amber};background:{amber_soft}}}
.f-foot{{border-top:1px solid {border};padding-top:8px;margin-top:8px;display:flex;flex-direction:column;gap:2px}}
.f-add{{display:flex;align-items:center;gap:6px;width:100%;border:0;background:transparent;color:{amber};font-size:12.4px;font-weight:600;padding:6px 9px;border-radius:9px;cursor:pointer}}
.f-add:hover{{background:{amber_soft}}}
.pane-list{{background:{bg_list};backdrop-filter:blur(22px) saturate(185%);-webkit-backdrop-filter:blur(22px) saturate(185%);border:1px solid {border};border-radius:16px;box-shadow:{specular},{shadow};display:flex;flex-direction:column;min-height:0;overflow:hidden;transition:opacity 140ms ease}}
.l-top{{padding:12px 12px 10px;border-bottom:1px solid {border}}}
.l-head{{display:flex;align-items:center;justify-content:space-between;gap:6px;margin-bottom:8px}}
.l-title{{font-size:15.5px;font-weight:700;margin:0;letter-spacing:-0.02em;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.l-empty-btn{{border:1px solid {border};background:transparent;color:{danger};border-radius:8px;padding:3px 8px;font-size:11px;font-weight:600;cursor:pointer;display:none}}
.l-empty-btn.show{{display:inline-flex}}
.l-search-wrap{{position:relative}}
.l-search-wrap svg{{position:absolute;left:9px;top:50%;transform:translateY(-50%);color:{muted};pointer-events:none}}
.l-search{{width:100%;height:31px;border-radius:10px;border:1px solid {border};background:{bg_elev};color:{ink};padding:0 10px 0 29px;font-size:12.4px;outline:none;box-shadow:inset 0 1px 2px rgba(0,0,0,0.04)}}
.l-search:focus{{border-color:{amber}}}
.n-scroll{{flex:1;overflow-y:auto;padding:7px 8px}}
.n-grp{{font-size:11px;font-weight:700;color:{muted};padding:9px 8px 4px;text-transform:uppercase;letter-spacing:0.05em}}
.n-card{{display:block;width:100%;text-align:left;border:1px solid transparent;border-radius:10px;background:transparent;color:{ink};padding:9px 11px;margin-bottom:3px;cursor:pointer;transition:background 100ms ease,border-color 100ms ease}}
.n-card:hover{{background:rgba(128,128,136,0.11)}}
.n-card.active{{background:{bg_sel};border-color:rgba(201,130,0,0.28);box-shadow:inset 0 1px 0 rgba(255,255,255,0.45)}}
.n-card-t{{font-size:12.9px;font-weight:700;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;margin-bottom:3px;display:flex;align-items:center;gap:5px}}
.n-card-m{{font-size:11.3px;color:{muted};white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.n-card-tags{{display:flex;gap:4px;margin-top:4px;flex-wrap:wrap}}
.n-tag-mini{{font-size:11px;color:{amber};background:{amber_soft};border-radius:6px;padding:1px 5px;font-weight:600}}
.pane-ed{{background:{bg_main};backdrop-filter:blur(20px) saturate(165%);-webkit-backdrop-filter:blur(20px) saturate(165%);border:1px solid {border};border-radius:16px;box-shadow:{specular},{shadow};display:flex;flex-direction:column;min-height:0;min-width:0;position:relative;overflow:hidden}}
.ed-bar{{display:flex;align-items:center;gap:2px;margin:10px 12px 0;padding:6px 10px;border:1px solid {border};border-radius:12px;background:{bg_elev};backdrop-filter:blur(24px) saturate(190%);-webkit-backdrop-filter:blur(24px) saturate(190%);box-shadow:{specular},0 6px 20px rgba(0,0,0,0.08);flex-wrap:nowrap;overflow-x:auto;flex-shrink:0}}
.ed-bar::-webkit-scrollbar{{height:0}}
.tb-btn{{height:28px;min-width:28px;padding:0 7px;border-radius:8px;border:0;background:transparent;color:{ink};font-size:12px;font-weight:600;cursor:pointer;display:inline-flex;align-items:center;justify-content:center;gap:4px;white-space:nowrap;flex-shrink:0;transition:background 100ms ease}}
.tb-btn:hover{{background:rgba(128,128,136,0.14)}}
.tb-btn.active{{background:{amber_soft};color:{amber}}}
.tb-btn.amber{{color:{amber}}}
.tb-btn.danger{{color:{danger}}}
.tb-sep{{width:1px;height:16px;background:{border};margin:0 4px;flex-shrink:0}}
.tb-status{{margin-left:auto;font-size:11px;color:{muted};padding:0 6px;white-space:nowrap;flex-shrink:0}}
.tbl-bar{{display:none;align-items:center;gap:4px;margin:6px 12px 0;padding:6px 12px;border:1px solid {border};border-radius:10px;background:{bg_list};backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);font-size:11.5px;flex-shrink:0}}
.tbl-bar.open{{display:flex}}
.find-bar{{display:none;align-items:center;gap:6px;margin:6px 12px 0;padding:6px 12px;border:1px solid {border};border-radius:10px;background:{bg_elev};backdrop-filter:blur(20px);-webkit-backdrop-filter:blur(20px);box-shadow:{specular};flex-shrink:0}}
.find-bar.open{{display:flex}}
.find-inp{{height:26px;border-radius:8px;border:1px solid {border};background:{bg_main};color:{ink};padding:0 9px;font-size:12px;width:210px;outline:none}}
.find-inp:focus{{border-color:{amber}}}
.find-cnt{{font-size:11px;color:{muted};min-width:48px}}
.pop{{display:none;position:fixed;z-index:50;background:{bg_elev};backdrop-filter:blur(24px) saturate(190%);-webkit-backdrop-filter:blur(24px) saturate(190%);border:1px solid {border};border-radius:14px;padding:10px;box-shadow:{specular},0 16px 40px rgba(0,0,0,0.22);min-width:196px}}
.pop.open{{display:block}}
.pop-title{{font-size:11px;font-weight:700;color:{muted};text-transform:uppercase;letter-spacing:0.06em;margin:0 0 6px 2px}}
.swatch-row{{display:flex;gap:6px;align-items:center}}
.swatch{{width:24px;height:24px;border-radius:6px;border:1px solid rgba(128,128,136,0.25);cursor:pointer;display:inline-flex;align-items:center;justify-content:center;font-size:11px;font-weight:700;color:#111}}
.swatch:hover{{transform:scale(1.1)}}
.out-item{{display:block;width:100%;text-align:left;border:0;background:transparent;color:{ink};border-radius:7px;padding:5px 8px;font-size:12px;cursor:pointer;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
.out-item:hover{{background:{amber_soft};color:{amber}}}
.out-item.h2{{padding-left:18px;color:{muted}}}
.out-item.h3{{padding-left:28px;color:{muted};font-size:11.3px}}
.slash-menu{{display:none;position:fixed;z-index:60;background:{bg_elev};backdrop-filter:blur(24px) saturate(190%);-webkit-backdrop-filter:blur(24px) saturate(190%);border:1px solid {border};border-radius:14px;padding:6px;box-shadow:{specular},0 18px 44px rgba(0,0,0,0.26);width:240px;max-height:310px;overflow-y:auto}}
.slash-menu.open{{display:block}}
.slash-item{{display:flex;align-items:center;gap:9px;width:100%;border:0;background:transparent;color:{ink};border-radius:9px;padding:7px 9px;cursor:pointer;text-align:left}}
.slash-item:hover,.slash-item.sel{{background:{amber_soft};color:{amber}}}
.slash-ico{{width:24px;height:24px;border-radius:6px;border:1px solid {border};display:inline-flex;align-items:center;justify-content:center;font-size:11px;font-weight:700;flex-shrink:0;background:{bg_main};color:{ink}}}
.slash-item.sel .slash-ico{{border-color:{amber};color:{amber}}}
.slash-meta{{display:flex;flex-direction:column;min-width:0}}
.slash-meta strong{{font-size:12.2px;font-weight:600}}
.slash-meta span{{font-size:11px;color:{muted}}}
.ed-meta{{text-align:center;font-size:11.2px;color:{muted};padding:12px 16px 2px;flex-shrink:0}}
.ed-src{{text-align:center;font-size:11.1px;color:{amber};padding:0 16px 4px;flex-shrink:0}}
.ed-wrap{{flex:1;overflow-y:auto;padding:14px 44px 56px}}
.ed-inner{{max-width:740px;margin:0 auto}}
.app.focus .ed-inner{{max-width:680px}}
.ed-title{{width:100%;border:0;background:transparent;color:{ink};font-size:28px;font-weight:800;letter-spacing:-0.028em;outline:none;margin:0 0 12px;line-height:1.2}}
.ed-body{{min-height:58vh;outline:none;font-size:14.8px;line-height:1.68;color:{ink};word-break:break-word}}
.ed-body:empty:before{{content:attr(data-placeholder);color:{muted};pointer-events:none}}
.ed-body h1{{font-size:23px;font-weight:800;letter-spacing:-0.02em;margin:18px 0 8px}}
.ed-body h2{{font-size:18.5px;font-weight:750;letter-spacing:-0.015em;margin:16px 0 6px}}
.ed-body h3{{font-size:15.5px;font-weight:700;margin:12px 0 4px}}
.ed-body blockquote{{margin:10px 0;padding:6px 14px;border-left:3px solid {amber};color:{muted};background:rgba(128,128,136,0.08);border-radius:0 8px 8px 0}}
.ed-callout{{margin:12px 0;padding:10px 14px;border-radius:10px;background:{callout_bg};border:1px solid {amber_soft};border-left:3px solid {amber}}}
.ed-body code{{font-family:ui-monospace,"SF Mono",Consolas,monospace;font-size:0.9em;background:{code_bg};border-radius:6px;padding:1.5px 5px}}
.ed-body pre{{font-family:ui-monospace,"SF Mono",Consolas,monospace;font-size:12.8px;line-height:1.55;background:{code_bg};border:1px solid {border};border-radius:10px;padding:12px 14px;overflow-x:auto;margin:12px 0}}
.ed-body pre code{{background:transparent;padding:0;border-radius:0}}
.ed-body hr{{border:0;border-top:1px solid {border};margin:18px 0}}
.ed-body a{{color:{amber};text-decoration:underline;text-underline-offset:2px}}
.ed-body img{{max-width:100%;border-radius:10px;margin:10px 0;border:1px solid {border};display:block}}
.ed-body table{{border-collapse:collapse;width:100%;margin:12px 0;border-radius:10px;overflow:hidden}}
.ed-body td,.ed-body th{{border:1px solid {border};padding:7px 10px;min-width:64px;text-align:left;vertical-align:top}}
.ed-body th{{background:{bg_list};font-weight:700;font-size:12.6px}}
.chk-line{{display:flex;align-items:flex-start;gap:8px;margin:4px 0}}
.chk-line input{{width:16px;height:16px;margin-top:4px;accent-color:{amber};cursor:pointer;flex-shrink:0}}
.chk-line.done span{{text-decoration:line-through;color:{muted}}}
.ed-foot{{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:7px 14px;border-top:1px solid {border};background:{bg_list};backdrop-filter:blur(18px);-webkit-backdrop-filter:blur(18px);font-size:11.2px;color:{muted};flex-shrink:0}}
.foot-group{{display:flex;align-items:center;gap:10px;flex-wrap:nowrap}}
.foot-sel{{height:24px;border-radius:7px;border:1px solid {border};background:{bg_elev};color:{ink};font-size:11px;padding:0 6px;outline:none;cursor:pointer}}
.lock-pill{{border:1px solid {border};background:transparent;color:{muted};border-radius:7px;padding:2px 8px;font-size:11px;font-weight:600;cursor:pointer;display:inline-flex;align-items:center;gap:4px}}
.lock-pill.locked{{border-color:{amber};color:{amber};background:{amber_soft}}}
svg{{display:block;flex-shrink:0}}
@media print{{
  .pane-folders,.pane-list,.ed-bar,.tbl-bar,.find-bar,.ed-foot,.pop,.slash-menu{{display:none !important}}
  .app{{display:block;height:auto}}
  html,body{{overflow:visible;background:#fff !important;color:#111 !important}}
  .ed-wrap{{overflow:visible;padding:0}}
  .ed-inner{{max-width:100%}}
}}
@media (prefers-reduced-motion: reduce) {{
  *, *::before, *::after {{ animation: none !important; transition: none !important; scroll-behavior: auto !important; }}
}}
</style></head><body>
<div id="app" class="app">
  <aside class="pane-folders">
    <div class="brand-row">
      <span class="brand-dot"><svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 20h9"/><path d="M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/></svg></span>
      <span>Vane Notes</span>
    </div>
    <div class="f-scroll">
      <div class="f-sec"><span>Library</span></div>
      <div id="f-list"></div>
      <div id="tag-sec" style="display:none">
        <div class="f-sec"><span>Tags</span><button type="button" id="btn-clear-tag" style="border:0;background:transparent;color:{amber};font-size:11px;font-weight:700;cursor:pointer;display:none">Clear</button></div>
        <div id="tag-rail" class="tag-rail"></div>
      </div>
    </div>
    <div class="f-foot">
      <button type="button" id="btn-new-folder" class="f-add">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
        <span>New Folder</span>
      </button>
    </div>
  </aside>

  <section class="pane-list">
    <div class="l-top">
      <div class="l-head">
        <h1 id="l-title" class="l-title">All Notes</h1>
        <button type="button" id="btn-empty-trash" class="l-empty-btn">Empty Trash</button>
      </div>
      <div class="l-search-wrap">
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
        <input id="n-search" class="l-search" type="search" placeholder="Search notes or #tag">
      </div>
    </div>
    <div id="n-scroll" class="n-scroll"></div>
  </section>

  <main class="pane-ed">
    <header class="ed-bar">
      <button type="button" class="tb-btn" id="btn-focus" title="Focus Mode (Ctrl+\\)">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M9 4v16"/></svg>
      </button>
      <button type="button" class="tb-btn amber" id="btn-new-note" title="New Note">
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
        <span>New</span>
      </button>
      <span class="tb-sep"></span>
      <button type="button" class="tb-btn" id="btn-undo" title="Undo (Ctrl+Z)"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M9 14 4 9l5-5"/><path d="M20 20v-7a4 4 0 0 0-4-4H4"/></svg></button>
      <button type="button" class="tb-btn" id="btn-redo" title="Redo (Ctrl+Y)"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="m15 14 5-5-5-5"/><path d="M4 20v-7a4 4 0 0 1 4-4h12"/></svg></button>
      <span class="tb-sep"></span>
      <button type="button" class="tb-btn" data-blk="H1" title="Heading 1">H1</button>
      <button type="button" class="tb-btn" data-blk="H2" title="Heading 2">H2</button>
      <button type="button" class="tb-btn" data-blk="H3" title="Heading 3">H3</button>
      <span class="tb-sep"></span>
      <button type="button" class="tb-btn" data-fmt="bold" title="Bold (Ctrl+B)"><b>B</b></button>
      <button type="button" class="tb-btn" data-fmt="italic" title="Italic (Ctrl+I)"><i>I</i></button>
      <button type="button" class="tb-btn" data-fmt="underline" title="Underline (Ctrl+U)"><u>U</u></button>
      <button type="button" class="tb-btn" data-fmt="strikeThrough" title="Strikethrough"><s>S</s></button>
      <button type="button" class="tb-btn" id="btn-hl" title="Highlight color">
        <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m9 11-6 6v3h9l3-3"/><path d="m22 12-4.6 4.6a2 2 0 0 1-2.8 0l-5.2-5.2a2 2 0 0 1 0-2.8L14 4"/></svg>
      </button>
      <span class="tb-sep"></span>
      <button type="button" class="tb-btn" id="btn-chk" title="Checklist"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="3" width="18" height="18" rx="3"/><path d="m9 12 2 2 4-4"/></svg></button>
      <button type="button" class="tb-btn" data-fmt="insertUnorderedList" title="Bullet list"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01"/></svg></button>
      <button type="button" class="tb-btn" id="btn-quote" title="Quote"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 21c3 0 7-1 7-8V5H4v7h3c0 3-1 5-4 6"/><path d="M15 21c3 0 7-1 7-8V5h-6v7h3c0 3-1 5-4 6"/></svg></button>
      <button type="button" class="tb-btn" id="btn-callout" title="Callout box"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="9"/><path d="M12 8v4M12 16h.01"/></svg></button>
      <button type="button" class="tb-btn" id="btn-code-blk" title="Code block"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m8 6-6 6 6 6M16 6l6 6-6 6"/></svg></button>
      <button type="button" class="tb-btn" id="btn-link" title="Insert link"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/></svg></button>
      <button type="button" class="tb-btn" id="btn-img" title="Insert image"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="9" cy="9" r="2"/><path d="m21 15-5-5L5 21"/></svg></button>
      <button type="button" class="tb-btn" id="btn-tbl" title="Insert table"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18M3 15h18M12 3v18"/></svg></button>
      <button type="button" class="tb-btn" id="btn-hr" title="Divider">—</button>
      <span class="tb-sep"></span>
      <button type="button" class="tb-btn" id="btn-outline" title="Document outline"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 6h16M4 12h10M4 18h14"/></svg></button>
      <button type="button" class="tb-btn" id="btn-find" title="Find in note (Ctrl+F)"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg></button>
      <button type="button" class="tb-btn" id="btn-pin" title="Pin / Unpin">Pin</button>
      <button type="button" class="tb-btn" id="btn-dup" title="Duplicate note"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg></button>
      <button type="button" class="tb-btn" id="btn-print" title="Print / Save PDF"><svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M6 9V2h12v7"/><path d="M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2"/><rect x="6" y="14" width="12" height="8"/></svg></button>
      <button type="button" class="tb-btn" id="btn-export" title="Export Markdown (.md)">.md</button>
      <button type="button" class="tb-btn danger" id="btn-del" title="Delete / Restore">Delete</button>
      <span id="save-state" class="tb-status">Saved</span>
    </header>

    <div id="tbl-bar" class="tbl-bar">
      <span style="color:{muted};font-weight:700">Table:</span>
      <button type="button" class="tb-btn" id="btn-tbl-row">+ Row</button>
      <button type="button" class="tb-btn" id="btn-tbl-col">+ Col</button>
      <button type="button" class="tb-btn danger" id="btn-tbl-del">Remove Table</button>
    </div>

    <div id="find-bar" class="find-bar">
      <input id="find-inp" class="find-inp" type="text" placeholder="Find in note...">
      <span id="find-cnt" class="find-cnt">0 matches</span>
      <button type="button" class="tb-btn" id="btn-find-prev" title="Previous">&#8593;</button>
      <button type="button" class="tb-btn" id="btn-find-next" title="Next">&#8595;</button>
      <button type="button" class="tb-btn" id="btn-find-close" title="Close">&#10005;</button>
    </div>

    <div id="ed-meta" class="ed-meta"></div>
    <div id="ed-src" class="ed-src"></div>
    <div id="ed-wrap" class="ed-wrap">
      <div class="ed-inner">
        <input id="ed-title" class="ed-title" type="text" placeholder="Untitled Note">
        <div id="ed-body" class="ed-body" contenteditable="true" data-placeholder="Start writing, or type / for commands, #tag to organize..."></div>
      </div>
    </div>

    <footer class="ed-foot">
      <div class="foot-group">
        <span id="stat-words">0 words</span>
        <span id="stat-chars">0 chars</span>
        <span id="stat-read">~1 min read</span>
      </div>
      <div class="foot-group">
        <label for="move-folder" style="color:{muted}">Folder</label>
        <select id="move-folder" class="foot-sel"></select>
        <button type="button" id="btn-lock" class="lock-pill" title="Toggle read-only lock">Unlocked</button>
      </div>
    </footer>
  </main>
</div>

<div id="hl-pop" class="pop">
  <div class="pop-title">Highlight</div>
  <div class="swatch-row">
    <button type="button" class="swatch" data-hl="#FEF08A" style="background:#FEF08A" title="Amber"></button>
    <button type="button" class="swatch" data-hl="#BBF7D0" style="background:#BBF7D0" title="Mint"></button>
    <button type="button" class="swatch" data-hl="#BAE6FD" style="background:#BAE6FD" title="Sky"></button>
    <button type="button" class="swatch" data-hl="#FECDD3" style="background:#FECDD3" title="Rose"></button>
    <button type="button" class="swatch" data-hl="#DDD6FE" style="background:#DDD6FE" title="Lavender"></button>
    <button type="button" class="swatch" data-hl="transparent" style="background:{bg_main};color:{muted}" title="Clear">&#10005;</button>
  </div>
</div>

<div id="out-pop" class="pop" style="width:248px;max-height:300px;overflow-y:auto">
  <div class="pop-title">Outline</div>
  <div id="out-list"></div>
</div>

<div id="slash-menu" class="slash-menu"></div>
<input id="img-file" type="file" accept="image/*" style="display:none">

<script id="notes-seed" type="application/json">{initial_json}</script>
<script>
(function(){{
  const seed = JSON.parse(document.getElementById("notes-seed").textContent || "{{}}");
  let store = {{
    folders: Array.isArray(seed.folders) && seed.folders.length ? seed.folders : [
      {{id:"quick",name:"Quick Notes"}},{{id:"clips",name:"Web Clips"}},{{id:"personal",name:"Personal"}}
    ],
    notes: Array.isArray(seed.notes) ? seed.notes : []
  }};
  let lockedIds = new Set();
  try {{ lockedIds = new Set(JSON.parse(localStorage.getItem("vane_notes_locked_ids") || "[]")); }} catch(_){{}}
  function saveLocked(){{ try {{ localStorage.setItem("vane_notes_locked_ids", JSON.stringify(Array.from(lockedIds))); }} catch(_){{}} }}

  let activeFolder = "all";
  let activeTag = "";
  let activeNoteId = (store.notes.find(n => !n.deleted) || {{}}).id || null;
  let searchQ = "";
  let saveTimer = null;
  let activeTableCell = null;
  let slashOpen = false;
  let slashIdx = 0;

  const SLASH_CMDS = [
    {{ id:"h1", ico:"H1", name:"Heading 1", desc:"Large section title" }},
    {{ id:"h2", ico:"H2", name:"Heading 2", desc:"Medium heading" }},
    {{ id:"h3", ico:"H3", name:"Heading 3", desc:"Small subheading" }},
    {{ id:"chk", ico:"☑", name:"Checklist", desc:"Interactive task item" }},
    {{ id:"ul", ico:"•", name:"Bullet List", desc:"Simple unordered list" }},
    {{ id:"ol", ico:"1.", name:"Numbered List", desc:"Ordered step list" }},
    {{ id:"quote", ico:"❝", name:"Blockquote", desc:"Highlight a citation" }},
    {{ id:"callout", ico:"!", name:"Callout", desc:"Emphasized note box" }},
    {{ id:"code", ico:"<>", name:"Code Block", desc:"Monospace snippet" }},
    {{ id:"table", ico:"⊞", name:"Table", desc:"2x2 structured grid" }},
    {{ id:"hr", ico:"—", name:"Divider", desc:"Horizontal rule" }},
    {{ id:"img", ico:"▣", name:"Image", desc:"Embed image from disk" }}
  ];

  const ICO_FOLDER = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/></svg>';
  const ICO_ALL = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M8 13h8M8 17h6"/></svg>';
  const ICO_PIN = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="m12 17v5M9 10.7V4h6v6.7l2 3.3H7z"/></svg>';
  const ICO_TRASH = '<svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6"/></svg>';
  const ICO_LOCK = '<svg width="11" height="11" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>';

  function nowSecs(){{ return Math.floor(Date.now()/1000); }}
  function esc(s){{ return String(s||"").replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;"); }}
  function stripHtml(h){{ const d = document.createElement("div"); d.innerHTML = h || ""; return (d.textContent||"").replace(/\s+/g," ").trim(); }}
  function fmtDate(sec){{
    if(!sec) return "";
    return new Date(sec * 1000).toLocaleString(undefined, {{ month:"short", day:"numeric", hour:"2-digit", minute:"2-digit" }});
  }}
  function extractTags(n){{
    const txt = (n.title || "") + " " + stripHtml(n.body_html);
    const re = /(^|[\s,(])#([a-zA-Z][a-zA-Z0-9_\-]{{1,24}})\b/g;
    const set = new Set(); let m;
    while((m = re.exec(txt)) !== null) set.add(m[2].toLowerCase());
    return Array.from(set);
  }}
  function collectAllTags(){{
    const map = new Map();
    store.notes.filter(n => !n.deleted).forEach(n => {{
      extractTags(n).forEach(t => map.set(t, (map.get(t)||0) + 1));
    }});
    return Array.from(map.entries()).sort((a,b) => b[1]-a[1] || a[0].localeCompare(b[0]));
  }}
  function persist(){{
    const st = document.getElementById("save-state");
    if(st) st.textContent = "Saving...";
    clearTimeout(saveTimer);
    saveTimer = setTimeout(function(){{
      try {{
        if(window.ipc && window.ipc.postMessage){{
          window.ipc.postMessage("vane_notes_save:" + JSON.stringify(store));
        }}
        if(st) st.textContent = "Saved";
      }} catch(_){{ if(st) st.textContent = "Error"; }}
    }}, 260);
  }}
  function currentNote(){{ return store.notes.find(n => n.id === activeNoteId) || null; }}
  function syncCurrentHtml(){{
    const n = currentNote(); if(!n || lockedIds.has(n.id)) return;
    const ed = document.getElementById("ed-body");
    ed.querySelectorAll('input[type="checkbox"]').forEach(cb => {{
      if(cb.checked) cb.setAttribute("checked","checked");
      else cb.removeAttribute("checked");
      const line = cb.closest(".chk-line");
      if(line) line.classList.toggle("done", cb.checked);
    }});
    n.body_html = ed.innerHTML;
    n.updated_secs = nowSecs();
    updateStats();
    persist();
  }}
  function updateStats(){{
    const n = currentNote();
    const txt = n ? stripHtml((n.title||"") + " " + (n.body_html||"")) : "";
    const words = txt ? txt.split(/\s+/).filter(Boolean).length : 0;
    const chars = txt.length;
    const mins = Math.max(1, Math.round(words / 200));
    document.getElementById("stat-words").textContent = words + (words === 1 ? " word" : " words");
    document.getElementById("stat-chars").textContent = chars + " chars";
    document.getElementById("stat-read").textContent = "~" + mins + " min read";
  }}
  function filteredNotes(){{
    const q = searchQ.trim().toLowerCase();
    return store.notes.filter(n => {{
      if(activeFolder === "trash"){{ if(!n.deleted) return false; }}
      else {{
        if(n.deleted) return false;
        if(activeFolder === "pinned" && !n.pinned) return false;
        else if(activeFolder !== "all" && activeFolder !== "pinned" && n.folder_id !== activeFolder) return false;
      }}
      if(activeTag && !extractTags(n).includes(activeTag)) return false;
      if(!q) return true;
      return (n.title||"").toLowerCase().includes(q) || stripHtml(n.body_html).toLowerCase().includes(q);
    }}).sort((a,b) => (b.pinned - a.pinned) || ((b.updated_secs||0) - (a.updated_secs||0)));
  }}
  function renderFolders(){{
    const root = document.getElementById("f-list"); root.innerHTML = "";
    const defaultIds = new Set(["quick","clips","personal"]);
    const items = [
      {{ id:"all", name:"All Notes", ico:ICO_ALL, cnt:store.notes.filter(n=>!n.deleted).length, del:false }},
      {{ id:"pinned", name:"Pinned", ico:ICO_PIN, cnt:store.notes.filter(n=>!n.deleted && n.pinned).length, del:false }},
      ...store.folders.map(f => ({{ id:f.id, name:f.name, ico:ICO_FOLDER, cnt:store.notes.filter(n=>!n.deleted && n.folder_id===f.id).length, del:!defaultIds.has(f.id) }})),
      {{ id:"trash", name:"Recently Deleted", ico:ICO_TRASH, cnt:store.notes.filter(n=>n.deleted).length, del:false }}
    ];
    items.forEach(it => {{
      const b = document.createElement("button");
      b.type = "button";
      b.className = "f-item" + (activeFolder === it.id && !activeTag ? " active" : "");
      b.innerHTML = `<span class="f-left">${{it.ico}}<span class="f-name">${{esc(it.name)}}</span></span><span class="f-right"><span class="f-cnt">${{it.cnt}}</span>${{it.del ? `<span class="f-del" data-del-f="${{esc(it.id)}}" title="Delete folder">&#10005;</span>` : ""}}</span>`;
      b.onclick = (ev) => {{
        const delId = ev.target && ev.target.getAttribute ? ev.target.getAttribute("data-del-f") : null;
        if(delId){{
          ev.stopPropagation();
          if(!confirm("Delete folder '" + it.name + "'? Notes inside will move to Quick Notes.")) return;
          store.notes.forEach(n => {{ if(n.folder_id === delId) n.folder_id = "quick"; }});
          store.folders = store.folders.filter(f => f.id !== delId);
          if(activeFolder === delId) activeFolder = "all";
          renderAll(); persist(); return;
        }}
        activeFolder = it.id; activeTag = "";
        document.getElementById("l-title").textContent = it.name;
        const list = filteredNotes();
        if(!list.some(n => n.id === activeNoteId)) activeNoteId = (list[0]||{{}}).id || null;
        renderAll();
      }};
      root.appendChild(b);
    }});
    const tags = collectAllTags();
    const tagSec = document.getElementById("tag-sec");
    const rail = document.getElementById("tag-rail");
    const clr = document.getElementById("btn-clear-tag");
    if(tags.length){{
      tagSec.style.display = "block";
      clr.style.display = activeTag ? "inline" : "none";
      rail.innerHTML = "";
      tags.forEach(([t, cnt]) => {{
        const p = document.createElement("button");
        p.type = "button";
        p.className = "tag-pill" + (activeTag === t ? " active" : "");
        p.textContent = "#" + t + " " + cnt;
        p.onclick = () => {{
          activeTag = activeTag === t ? "" : t;
          document.getElementById("l-title").textContent = activeTag ? ("#" + activeTag) : "All Notes";
          const list = filteredNotes();
          if(!list.some(n => n.id === activeNoteId)) activeNoteId = (list[0]||{{}}).id || null;
          renderAll();
        }};
        rail.appendChild(p);
      }});
    }} else tagSec.style.display = "none";

    const sel = document.getElementById("move-folder");
    sel.innerHTML = "";
    store.folders.forEach(f => {{
      const opt = document.createElement("option"); opt.value = f.id; opt.textContent = f.name;
      sel.appendChild(opt);
    }});
    document.getElementById("btn-empty-trash").classList.toggle("show", activeFolder === "trash" && store.notes.some(n => n.deleted));
  }}
  function renderList(){{
    const root = document.getElementById("n-scroll"); root.innerHTML = "";
    const list = filteredNotes();
    if(!list.length){{
      root.innerHTML = '<div style="padding:28px 14px;text-align:center;color:{muted};font-size:12.4px;">No notes found.<br>Click <b>+ New</b> to create one.</div>';
      return;
    }}
    const now = nowSecs();
    const groups = [
      ["Pinned", list.filter(n => n.pinned && activeFolder !== "trash")],
      ["Today", list.filter(n => (!n.pinned || activeFolder==="trash") && (now - (n.updated_secs||0)) < 86400)],
      ["Previous 7 Days", list.filter(n => (!n.pinned || activeFolder==="trash") && (now - (n.updated_secs||0)) >= 86400 && (now - (n.updated_secs||0)) < 604800)],
      ["Earlier", list.filter(n => (!n.pinned || activeFolder==="trash") && (now - (n.updated_secs||0)) >= 604800)]
    ];
    groups.forEach(([lbl, arr]) => {{
      if(!arr.length) return;
      const g = document.createElement("div"); g.className = "n-grp"; g.textContent = lbl; root.appendChild(g);
      arr.forEach(n => {{
        const c = document.createElement("button");
        c.type = "button";
        c.className = "n-card" + (n.id === activeNoteId ? " active" : "");
        const prev = stripHtml(n.body_html).slice(0, 74) || "No additional text";
        const tags = extractTags(n).slice(0, 3);
        const lockHtml = lockedIds.has(n.id) ? ICO_LOCK : "";
        const tagHtml = tags.length ? `<div class="n-card-tags">${{tags.map(t=>`<span class="n-tag-mini">#${{esc(t)}}</span>`).join("")}}</div>` : "";
        c.innerHTML = `<div class="n-card-t">${{lockHtml}}<span>${{esc(n.title || "Untitled Note")}}</span></div><div class="n-card-m">${{esc(fmtDate(n.updated_secs))}} &middot; ${{esc(prev)}}</div>${{tagHtml}}`;
        c.onclick = () => {{ activeNoteId = n.id; renderList(); renderEditor(); }};
        root.appendChild(c);
      }});
    }});
  }}
  function renderEditor(){{
    const n = currentNote();
    const wrap = document.getElementById("ed-wrap");
    const meta = document.getElementById("ed-meta");
    const src = document.getElementById("ed-src");
    const edTitle = document.getElementById("ed-title");
    const edBody = document.getElementById("ed-body");
    const pinBtn = document.getElementById("btn-pin");
    const delBtn = document.getElementById("btn-del");
    const lockBtn = document.getElementById("btn-lock");
    const sel = document.getElementById("move-folder");
    if(!n){{
      wrap.style.opacity = "0.4";
      edTitle.value = ""; edBody.innerHTML = "";
      edTitle.readOnly = true; edBody.setAttribute("contenteditable","false");
      meta.textContent = "Select a note or click + New";
      src.textContent = "";
      updateStats(); return;
    }}
    const locked = lockedIds.has(n.id);
    wrap.style.opacity = "1";
    edTitle.value = n.title || "";
    edBody.innerHTML = n.body_html || "";
    edTitle.readOnly = locked;
    edBody.setAttribute("contenteditable", locked ? "false" : "true");
    meta.textContent = (locked ? "Locked · Read-only · " : "") + "Edited " + fmtDate(n.updated_secs);
    src.innerHTML = n.source_url ? `Clipped from <a href="${{esc(n.source_url)}}">${{esc(n.source_url.slice(0,68))}}</a>` : "";
    pinBtn.textContent = n.pinned ? "Unpin" : "Pin";
    pinBtn.classList.toggle("active", !!n.pinned);
    delBtn.textContent = n.deleted ? "Restore" : "Delete";
    lockBtn.classList.toggle("locked", locked);
    lockBtn.innerHTML = locked ? (ICO_LOCK + " Locked") : "Unlocked";
    sel.value = n.folder_id || "quick";
    sel.disabled = locked;
    updateStats();
  }}
  function renderAll(){{ renderFolders(); renderList(); renderEditor(); }}

  // Popover helper
  function closePops(){{
    document.querySelectorAll(".pop").forEach(p => p.classList.remove("open"));
    hideSlash();
  }}
  function openPopNear(pop, btn){{
    const was = pop.classList.contains("open");
    closePops();
    if(was) return;
    const r = btn.getBoundingClientRect();
    pop.style.top = (r.bottom + 6) + "px";
    pop.style.left = Math.max(8, Math.min(window.innerWidth - 260, r.left)) + "px";
    pop.classList.add("open");
  }}

  // Slash command palette
  const slashEl = document.getElementById("slash-menu");
  function renderSlash(){{
    slashEl.innerHTML = "";
    SLASH_CMDS.forEach((cmd, i) => {{
      const b = document.createElement("button");
      b.type = "button";
      b.className = "slash-item" + (i === slashIdx ? " sel" : "");
      b.innerHTML = `<span class="slash-ico">${{cmd.ico}}</span><span class="slash-meta"><strong>${{cmd.name}}</strong><span>${{cmd.desc}}</span></span>`;
      b.onmousedown = (ev) => {{ ev.preventDefault(); execSlash(cmd.id); }};
      slashEl.appendChild(b);
    }});
  }}
  function showSlash(){{
    const sel = window.getSelection();
    if(!sel || !sel.rangeCount) return;
    const r = sel.getRangeAt(0).getBoundingClientRect();
    slashIdx = 0; renderSlash();
    slashEl.style.left = Math.max(12, Math.min(window.innerWidth - 252, r.left || 240)) + "px";
    slashEl.style.top = Math.min(window.innerHeight - 320, (r.bottom || 180) + 6) + "px";
    slashEl.classList.add("open");
    slashOpen = true;
  }}
  function hideSlash(){{ slashEl.classList.remove("open"); slashOpen = false; }}
  function stripLeadingSlash(){{
    const sel = window.getSelection();
    if(!sel || !sel.rangeCount) return;
    const rng = sel.getRangeAt(0);
    const node = rng.startContainer;
    if(node && node.nodeType === 3 && rng.startOffset > 0){{
      const prev = node.textContent[rng.startOffset - 1];
      if(prev === "/"){{
        node.textContent = node.textContent.slice(0, rng.startOffset - 1) + node.textContent.slice(rng.startOffset);
        const nr = document.createRange(); nr.setStart(node, Math.max(0, rng.startOffset - 1)); nr.collapse(true);
        sel.removeAllRanges(); sel.addRange(nr);
      }}
    }}
  }}
  function execSlash(id){{
    hideSlash(); stripLeadingSlash();
    const ed = document.getElementById("ed-body"); ed.focus();
    if(id === "h1" || id === "h2" || id === "h3") document.execCommand("formatBlock", false, id.toUpperCase());
    else if(id === "ul") document.execCommand("insertUnorderedList");
    else if(id === "ol") document.execCommand("insertOrderedList");
    else if(id === "quote") document.execCommand("formatBlock", false, "BLOCKQUOTE");
    else if(id === "chk") insertChecklist();
    else if(id === "callout") document.execCommand("insertHTML", false, '<div class="ed-callout"><b>Note:</b> Type your callout here…</div><p><br></p>');
    else if(id === "code") document.execCommand("insertHTML", false, '<pre><code>// code snippet</code></pre><p><br></p>');
    else if(id === "table") insertTable();
    else if(id === "hr") document.execCommand("insertHTML", false, '<hr><p><br></p>');
    else if(id === "img") document.getElementById("img-file").click();
    syncCurrentHtml();
  }}
  function insertChecklist(){{
    document.getElementById("ed-body").focus();
    document.execCommand("insertHTML", false, '<div class="chk-line"><input type="checkbox"><span>&nbsp;</span></div>');
  }}
  function insertTable(){{
    document.getElementById("ed-body").focus();
    document.execCommand("insertHTML", false, '<table><tr><th>Column 1</th><th>Column 2</th></tr><tr><td>&nbsp;</td><td>&nbsp;</td></tr></table><p><br></p>');
  }}

  // Live Markdown input rules (# , ## , ### , - , 1. , [] , > , ---)
  function tryMarkdownShortcut(ev){{
    const sel = window.getSelection(); if(!sel || !sel.rangeCount) return false;
    const node = sel.anchorNode; if(!node || node.nodeType !== 3) return false;
    const txt = node.textContent.slice(0, sel.anchorOffset);
    if(ev.key === " "){{
      const rules = [
        ["###", () => document.execCommand("formatBlock", false, "H3")],
        ["##",  () => document.execCommand("formatBlock", false, "H2")],
        ["#",   () => document.execCommand("formatBlock", false, "H1")],
        ["-",   () => document.execCommand("insertUnorderedList")],
        ["*",   () => document.execCommand("insertUnorderedList")],
        ["1.",  () => document.execCommand("insertOrderedList")],
        [">",   () => document.execCommand("formatBlock", false, "BLOCKQUOTE")],
        ["[]",  () => insertChecklist()],
        ["[ ]", () => insertChecklist()]
      ];
      for(const [pat, fn] of rules){{
        if(txt === pat){{
          ev.preventDefault();
          node.textContent = node.textContent.slice(pat.length);
          const nr = document.createRange(); nr.setStart(node, 0); nr.collapse(true);
          sel.removeAllRanges(); sel.addRange(nr);
          fn(); syncCurrentHtml(); return true;
        }}
      }}
    }}
    if(ev.key === "Enter" && txt.trim() === "---"){{
      ev.preventDefault();
      node.textContent = "";
      document.execCommand("insertHTML", false, "<hr><p><br></p>");
      syncCurrentHtml(); return true;
    }}
    return false;
  }}

  // Clean HTML -> Markdown exporter
  function htmlToMd(html){{
    const doc = document.createElement("div"); doc.innerHTML = html || "";
    function walk(node){{
      if(node.nodeType === 3) return node.textContent;
      if(node.nodeType !== 1) return "";
      const tag = node.tagName.toLowerCase();
      const inner = Array.from(node.childNodes).map(walk).join("");
      if(tag === "h1") return "\n# " + inner.trim() + "\n\n";
      if(tag === "h2") return "\n## " + inner.trim() + "\n\n";
      if(tag === "h3") return "\n### " + inner.trim() + "\n\n";
      if(tag === "p" || tag === "div"){{
        if(node.classList.contains("chk-line")){{
          const cb = node.querySelector('input[type="checkbox"]');
          return "- [" + (cb && cb.checked ? "x" : " ") + "] " + inner.trim() + "\n";
        }}
        if(node.classList.contains("ed-callout")) return "\n> " + inner.trim().replace(/\n/g, "\n> ") + "\n\n";
        return inner.trim() ? inner.trim() + "\n\n" : "\n";
      }}
      if(tag === "br") return "\n";
      if(tag === "b" || tag === "strong") return "**" + inner + "**";
      if(tag === "i" || tag === "em") return "*" + inner + "*";
      if(tag === "s" || tag === "strike" || tag === "del") return "~~" + inner + "~~";
      if(tag === "code") return node.parentElement && node.parentElement.tagName.toLowerCase()==="pre" ? inner : "`" + inner + "`";
      if(tag === "pre") return "\n```\n" + inner.replace(/\n+$/,"") + "\n```\n\n";
      if(tag === "blockquote") return "\n> " + inner.trim().replace(/\n/g,"\n> ") + "\n\n";
      if(tag === "hr") return "\n---\n\n";
      if(tag === "a") return "[" + inner + "](" + (node.getAttribute("href")||"") + ")";
      if(tag === "img") return "![" + (node.getAttribute("alt")||"image") + "](" + (node.getAttribute("src")||"") + ")\n";
      if(tag === "ul") return Array.from(node.children).map(li => "- " + walk(li).trim()).join("\n") + "\n\n";
      if(tag === "ol") return Array.from(node.children).map((li,i) => (i+1) + ". " + walk(li).trim()).join("\n") + "\n\n";
      if(tag === "table"){{
        const rows = Array.from(node.querySelectorAll("tr")).map(tr => Array.from(tr.children).map(c => walk(c).trim().replace(/\|/g,"\\|")));
        if(!rows.length) return "";
        const head = "| " + rows[0].join(" | ") + " |";
        const sep = "| " + rows[0].map(() => "---").join(" | ") + " |";
        const body = rows.slice(1).map(r => "| " + r.join(" | ") + " |").join("\n");
        return "\n" + head + "\n" + sep + (body ? "\n" + body : "") + "\n\n";
      }}
      return inner;
    }}
    return walk(doc).replace(/\n{{3,}}/g, "\n\n").trim();
  }}

  // Event wiring
  const edBody = document.getElementById("ed-body");
  document.getElementById("n-search").addEventListener("input", e => {{ searchQ = e.target.value; renderList(); }});
  document.getElementById("btn-clear-tag").onclick = () => {{ activeTag = ""; document.getElementById("l-title").textContent = "All Notes"; renderAll(); }};
  document.getElementById("ed-title").addEventListener("input", e => {{
    const n = currentNote(); if(!n || lockedIds.has(n.id)) return;
    n.title = e.target.value; n.updated_secs = nowSecs();
    document.getElementById("ed-meta").textContent = "Edited " + fmtDate(n.updated_secs);
    renderList(); renderFolders(); updateStats(); persist();
  }});
  edBody.addEventListener("input", () => {{ syncCurrentHtml(); renderList(); }});
  edBody.addEventListener("change", (ev) => {{
    if(ev.target && ev.target.type === "checkbox"){{ syncCurrentHtml(); }}
  }});
  edBody.addEventListener("keydown", (ev) => {{
    if(slashOpen){{
      if(ev.key === "ArrowDown"){{ ev.preventDefault(); slashIdx = (slashIdx + 1) % SLASH_CMDS.length; renderSlash(); return; }}
      if(ev.key === "ArrowUp"){{ ev.preventDefault(); slashIdx = (slashIdx - 1 + SLASH_CMDS.length) % SLASH_CMDS.length; renderSlash(); return; }}
      if(ev.key === "Enter"){{ ev.preventDefault(); execSlash(SLASH_CMDS[slashIdx].id); return; }}
      if(ev.key === "Escape"){{ ev.preventDefault(); hideSlash(); return; }}
    }}
    if(tryMarkdownShortcut(ev)) return;
    if(ev.key === "/" && !ev.ctrlKey && !ev.metaKey && !ev.altKey){{
      const sel = window.getSelection();
      const txt = sel && sel.anchorNode && sel.anchorNode.nodeType === 3 ? sel.anchorNode.textContent.slice(0, sel.anchorOffset) : "";
      if(!txt.length || /\s$/.test(txt)) setTimeout(showSlash, 10);
    }} else if(slashOpen && ev.key.length === 1){{
      hideSlash();
    }}
  }});
  edBody.addEventListener("click", (ev) => {{
    const td = ev.target && ev.target.closest ? ev.target.closest("td,th") : null;
    activeTableCell = td;
    document.getElementById("tbl-bar").classList.toggle("open", !!td);
  }});
  document.addEventListener("keydown", (ev) => {{
    if((ev.ctrlKey || ev.metaKey) && ev.key === "\\"){{ ev.preventDefault(); document.getElementById("app").classList.toggle("focus"); }}
    if((ev.ctrlKey || ev.metaKey) && ev.key.toLowerCase() === "f"){{
      ev.preventDefault();
      const fb = document.getElementById("find-bar"); fb.classList.add("open");
      document.getElementById("find-inp").focus(); document.getElementById("find-inp").select();
    }}
    if(ev.key === "Escape"){{ closePops(); document.getElementById("find-bar").classList.remove("open"); }}
  }});
  document.addEventListener("click", (ev) => {{
    if(!ev.target.closest(".pop") && !ev.target.closest("#btn-hl") && !ev.target.closest("#btn-outline")) closePops();
  }});

  document.getElementById("btn-focus").onclick = () => {{
    const on = document.getElementById("app").classList.toggle("focus");
    document.getElementById("btn-focus").classList.toggle("active", on);
  }};
  document.getElementById("btn-new-note").onclick = () => {{
    const fid = (activeFolder !== "all" && activeFolder !== "pinned" && activeFolder !== "trash") ? activeFolder : "quick";
    const id = "note-" + Date.now(); const t = nowSecs();
    store.notes.unshift({{ id, folder_id:fid, title:"Untitled Note", body_html:"", pinned:false, created_secs:t, updated_secs:t, source_url:"", deleted:false }});
    activeNoteId = id; if(activeFolder === "trash") activeFolder = "all"; activeTag = "";
    renderAll(); persist();
    document.getElementById("ed-title").focus(); document.getElementById("ed-title").select();
  }};
  document.getElementById("btn-new-folder").onclick = () => {{
    const name = prompt("New folder name:");
    if(!name || !name.trim()) return;
    const id = "f-" + Date.now();
    store.folders.push({{ id, name:name.trim() }});
    activeFolder = id; activeTag = "";
    document.getElementById("l-title").textContent = name.trim();
    renderAll(); persist();
  }};
  document.getElementById("btn-empty-trash").onclick = () => {{
    if(!confirm("Permanently delete all notes in Recently Deleted?")) return;
    store.notes = store.notes.filter(n => !n.deleted);
    activeNoteId = null; renderAll(); persist();
  }};
  document.getElementById("btn-undo").onclick = () => {{ edBody.focus(); document.execCommand("undo"); }};
  document.getElementById("btn-redo").onclick = () => {{ edBody.focus(); document.execCommand("redo"); }};
  document.querySelectorAll("[data-blk]").forEach(b => b.onclick = () => {{
    edBody.focus(); document.execCommand("formatBlock", false, b.getAttribute("data-blk")); syncCurrentHtml();
  }});
  document.querySelectorAll("[data-fmt]").forEach(b => b.onclick = () => {{
    edBody.focus(); document.execCommand(b.getAttribute("data-fmt"), false, null); syncCurrentHtml();
  }});
  document.getElementById("btn-hl").onclick = (ev) => {{ ev.stopPropagation(); openPopNear(document.getElementById("hl-pop"), ev.currentTarget); }};
  document.querySelectorAll("[data-hl]").forEach(s => s.onclick = () => {{
    edBody.focus();
    const col = s.getAttribute("data-hl");
    document.execCommand("hiliteColor", false, col === "transparent" ? "inherit" : col);
    closePops(); syncCurrentHtml();
  }});
  document.getElementById("btn-chk").onclick = () => {{ insertChecklist(); syncCurrentHtml(); }};
  document.getElementById("btn-quote").onclick = () => {{ edBody.focus(); document.execCommand("formatBlock", false, "BLOCKQUOTE"); syncCurrentHtml(); }};
  document.getElementById("btn-callout").onclick = () => {{ execSlash("callout"); }};
  document.getElementById("btn-code-blk").onclick = () => {{ execSlash("code"); }};
  document.getElementById("btn-hr").onclick = () => {{ execSlash("hr"); }};
  document.getElementById("btn-tbl").onclick = () => {{ insertTable(); syncCurrentHtml(); }};
  document.getElementById("btn-tbl-row").onclick = () => {{
    if(!activeTableCell) return;
    const tbl = activeTableCell.closest("table"); if(!tbl) return;
    const cols = tbl.rows[0] ? tbl.rows[0].cells.length : 2;
    const tr = tbl.insertRow(-1);
    for(let i=0;i<cols;i++){{ const td = tr.insertCell(-1); td.innerHTML = "&nbsp;"; }}
    syncCurrentHtml();
  }};
  document.getElementById("btn-tbl-col").onclick = () => {{
    if(!activeTableCell) return;
    const tbl = activeTableCell.closest("table"); if(!tbl) return;
    Array.from(tbl.rows).forEach((tr, ri) => {{
      const cell = document.createElement(ri === 0 ? "th" : "td");
      cell.innerHTML = ri === 0 ? "Column" : "&nbsp;";
      tr.appendChild(cell);
    }});
    syncCurrentHtml();
  }};
  document.getElementById("btn-tbl-del").onclick = () => {{
    if(!activeTableCell) return;
    const tbl = activeTableCell.closest("table"); if(tbl) tbl.remove();
    activeTableCell = null; document.getElementById("tbl-bar").classList.remove("open");
    syncCurrentHtml();
  }};
  document.getElementById("btn-link").onclick = () => {{
    const url = prompt("Enter URL (https://...):", "https://");
    if(!url || !url.trim()) return;
    edBody.focus(); document.execCommand("createLink", false, url.trim()); syncCurrentHtml();
  }};
  document.getElementById("btn-img").onclick = () => document.getElementById("img-file").click();
  document.getElementById("img-file").addEventListener("change", (ev) => {{
    const file = ev.target.files && ev.target.files[0]; if(!file) return;
    const reader = new FileReader();
    reader.onload = () => {{
      edBody.focus();
      document.execCommand("insertHTML", false, `<img src="${{reader.result}}" alt="${{esc(file.name)}}"><p><br></p>`);
      syncCurrentHtml();
    }};
    reader.readAsDataURL(file); ev.target.value = "";
  }});
  document.getElementById("btn-outline").onclick = (ev) => {{
    ev.stopPropagation();
    const list = document.getElementById("out-list"); list.innerHTML = "";
    const heads = edBody.querySelectorAll("h1,h2,h3");
    if(!heads.length) list.innerHTML = '<div style="font-size:11.6px;color:{muted};padding:6px">Add H1/H2/H3 headings to see outline.</div>';
    else heads.forEach(h => {{
      const b = document.createElement("button"); b.type = "button";
      b.className = "out-item " + h.tagName.toLowerCase();
      b.textContent = h.textContent.trim() || "(Empty heading)";
      b.onclick = () => {{ h.scrollIntoView({{ behavior:"smooth", block:"center" }}); closePops(); }};
      list.appendChild(b);
    }});
    openPopNear(document.getElementById("out-pop"), ev.currentTarget);
  }};
  document.getElementById("btn-find").onclick = () => {{
    const fb = document.getElementById("find-bar"); fb.classList.toggle("open");
    if(fb.classList.contains("open")){{ document.getElementById("find-inp").focus(); }}
  }};
  function runFind(backwards){{
    const q = document.getElementById("find-inp").value;
    const cntEl = document.getElementById("find-cnt");
    if(!q){{ cntEl.textContent = "0 matches"; return; }}
    const bodyTxt = stripHtml(edBody.innerHTML).toLowerCase();
    const ql = q.toLowerCase();
    let count = 0, idx = 0;
    while((idx = bodyTxt.indexOf(ql, idx)) !== -1){{ count++; idx += ql.length; }}
    cntEl.textContent = count + (count === 1 ? " match" : " matches");
    if(typeof window.find === "function") window.find(q, false, !!backwards, true, false, false, false);
  }}
  document.getElementById("find-inp").addEventListener("input", () => runFind(false));
  document.getElementById("btn-find-next").onclick = () => runFind(false);
  document.getElementById("btn-find-prev").onclick = () => runFind(true);
  document.getElementById("btn-find-close").onclick = () => document.getElementById("find-bar").classList.remove("open");
  document.getElementById("btn-pin").onclick = () => {{
    const n = currentNote(); if(!n) return;
    n.pinned = !n.pinned; n.updated_secs = nowSecs(); renderAll(); persist();
  }};
  document.getElementById("btn-dup").onclick = () => {{
    const n = currentNote(); if(!n) return;
    const t = nowSecs(); const id = "note-" + Date.now();
    store.notes.unshift({{ ...n, id, title:(n.title||"Untitled") + " (Copy)", pinned:false, created_secs:t, updated_secs:t, deleted:false }});
    activeNoteId = id; renderAll(); persist();
  }};
  document.getElementById("btn-print").onclick = () => window.print();
  document.getElementById("btn-export").onclick = () => {{
    const n = currentNote(); if(!n) return;
    const md = "# " + (n.title || "Note") + "\n\n" + htmlToMd(n.body_html) + "\n";
    const blob = new Blob([md], {{ type:"text/markdown;charset=utf-8" }});
    const a = document.createElement("a"); a.href = URL.createObjectURL(blob);
    a.download = (n.title || "note").replace(/[^\w\-]+/g, "_") + ".md"; a.click();
  }};
  document.getElementById("btn-del").onclick = () => {{
    const n = currentNote(); if(!n) return;
    if(n.deleted && activeFolder === "trash"){{
      n.deleted = false; n.updated_secs = nowSecs();
    }} else {{
      n.deleted = true; n.updated_secs = nowSecs();
    }}
    const list = filteredNotes();
    activeNoteId = (list[0]||{{}}).id || null;
    renderAll(); persist();
  }};
  document.getElementById("move-folder").addEventListener("change", (ev) => {{
    const n = currentNote(); if(!n || lockedIds.has(n.id)) return;
    n.folder_id = ev.target.value; n.updated_secs = nowSecs();
    renderFolders(); renderList(); persist();
  }});
  document.getElementById("btn-lock").onclick = () => {{
    const n = currentNote(); if(!n) return;
    if(lockedIds.has(n.id)) lockedIds.delete(n.id);
    else lockedIds.add(n.id);
    saveLocked(); renderList(); renderEditor();
  }};

  renderAll();
}})();
</script></body></html>"####
    );
    ("Vane Notes".to_string(), html)
}

fn build_shield_dashboard(data: &InternalPageData) -> (String, String) {
    let global_cls = if data.shield_enabled { "vane-sw on" } else { "vane-sw" };
    let mode_lbl = |m: u8| match m {
        0 => "Off",
        1 => "Basic",
        3 => "Strict",
        _ => "Moderate",
    };
    let mode_btns: String = [(0u8, "Off"), (1, "Basic"), (2, "Moderate"), (3, "Strict")]
        .iter()
        .map(|(m, lbl)| {
            let act = if data.shield_default_mode == *m { " active" } else { "" };
            format!(
                r#"<button type="button" class="btn-ghost{act}" data-cmd="shield_default_mode:{m}">{lbl}</button>"#
            )
        })
        .collect();

    let site_rows_html = if data.shield_site_rows.is_empty() {
        r#"<tr><td colspan="6" style="color:var(--muted);text-align:center;padding:18px;">No site activity or overrides recorded yet. Browse a page to inspect per-site protection.</td></tr>"#.to_string()
    } else {
        data.shield_site_rows
            .iter()
            .map(|(host, override_opt, counts)| {
                let eh = html_escape(host);
                let cur_val = match override_opt {
                    Some(m) => m.to_string(),
                    None => "default".to_string(),
                };
                let sel_opt = |v: &str, lbl: &str| {
                    let s = if cur_val == v { " selected" } else { "" };
                    format!(r#"<option value="{v}"{s}>{lbl}</option>"#)
                };
                let opts = format!(
                    "{}{}{}{}{}",
                    sel_opt("default", &format!("Default ({})", mode_lbl(data.shield_default_mode))),
                    sel_opt("0", "Off"),
                    sel_opt("1", "Basic"),
                    sel_opt("2", "Moderate"),
                    sel_opt("3", "Strict"),
                );
                format!(
                    r#"<tr><td><strong>{eh}</strong></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td><select class="shield-sel" data-shield-site="{eh}" aria-label="Shield mode for {eh}">{opts}</select></td></tr>"#,
                    counts[0], counts[1], counts[2], counts[3]
                )
            })
            .collect()
    };

    let custom_rules_html = if data.shield_custom_rules.is_empty() {
        r#"<div class="empty">No custom rules yet. Add a domain (<code>ads.example.com</code>), allow rule (<code>@@example.com</code>), or substring (<code>/tracking/pixel</code>).</div>"#.to_string()
    } else {
        data.shield_custom_rules
            .iter()
            .enumerate()
            .map(|(i, rule)| {
                format!(
                    r#"<div class="row"><code style="font-size:12.5px;">{}</code><button type="button" class="btn-ghost" data-cmd="shield_del_rule:{i}">Remove</button></div>"#,
                    html_escape(rule)
                )
            })
            .collect()
    };

    let cosmetic_html = if data.shield_cosmetic_rows.is_empty() {
        String::new()
    } else {
        let mut s = String::from(r#"<section class="group"><h2 class="group-title">Element Picker (Cosmetic Rules)</h2>"#);
        for (host, sels) in &data.shield_cosmetic_rows {
            let eh = html_escape(host);
            for (idx, sel) in sels.iter().enumerate() {
                s.push_str(&format!(
                    r#"<div class="row"><div><p class="row-title">{eh}</p><p class="row-sub"><code>{}</code></p></div><button type="button" class="btn-ghost" data-cmd="shield_del_cosmetic:{eh}:{idx}">Remove</button></div>"#,
                    html_escape(sel)
                ));
            }
        }
        s.push_str("</section>");
        s
    };

    let log_html = if data.shield_recent_blocks.is_empty() {
        r#"<div class="empty">Live request log is empty. Blocked ads, trackers, and popups will appear here in real time.</div>"#.to_string()
    } else {
        data.shield_recent_blocks
            .iter()
            .take(40)
            .map(|(host, url, cat, rule)| {
                let eh = html_escape(host);
                let badge_cls = match cat.as_str() {
                    "Ads" => "badge err",
                    "Popup" => "badge off",
                    _ => "badge",
                };
                format!(
                    r#"<div class="row"><div style="min-width:0;flex:1;"><p class="row-title" style="display:flex;align-items:center;gap:8px;"><span class="{badge_cls}">{}</span><span>{eh}</span></p><p class="row-sub">{} &middot; rule: {}</p></div><button type="button" class="btn-ghost" data-cmd="shield_allow_host:{eh}">Allow</button></div>"#,
                    html_escape(cat),
                    html_escape(url),
                    html_escape(rule)
                )
            })
            .collect()
    };

    let body = format!(
        r#"<main class="page-wrap" style="max-width:980px;">
  <header class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Vane Shield Dashboard</h1>
        <p class="page-sub">Native VaneSDK v0.5.0 pre-socket blocker &middot; Ads, trackers, popups &amp; cosmetic filters</p>
      </div>
    </div>
    <label class="ext-sw-label">
      <span>{}</span>
      <button type="button" class="{global_cls}" data-cmd="shield_toggle_global" aria-label="Toggle Vane Shield"></button>
    </label>
  </header>
  {}
  <section class="group">
    <div class="row" style="flex-wrap:wrap;">
      <div>
        <p class="row-title">Default Protection Mode</p>
        <p class="row-sub">Basic blocks ads/popups &middot; Moderate adds trackers &middot; Strict strips tracking query parameters</p>
      </div>
      <div class="controls-row">{mode_btns}</div>
    </div>
  </section>
  <section class="shield-kpi-grid" aria-label="Shield statistics">
    <div class="shield-kpi"><div class="shield-kpi-val">{}</div><div class="shield-kpi-lbl">Total Blocked</div></div>
    <div class="shield-kpi"><div class="shield-kpi-val">{}</div><div class="shield-kpi-lbl">Ads</div></div>
    <div class="shield-kpi"><div class="shield-kpi-val">{}</div><div class="shield-kpi-lbl">Trackers</div></div>
    <div class="shield-kpi"><div class="shield-kpi-val">{}</div><div class="shield-kpi-lbl">Popups</div></div>
    <div class="shield-kpi"><div class="shield-kpi-val">{}</div><div class="shield-kpi-lbl">Protected Sites</div></div>
  </section>
  <section class="group">
    <h2 class="group-title">Per-Site Controls &amp; Stats</h2>
    <div class="sf-card" style="overflow-x:auto;">
      <table class="shield-table">
        <thead><tr><th>Site</th><th>Ads</th><th>Trackers</th><th>Popups</th><th>Custom</th><th>Mode</th></tr></thead>
        <tbody>{site_rows_html}</tbody>
      </table>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">Custom Filter Rules</h2>
    <form id="vane-shield-rule-form" class="inline-form" style="margin-bottom:10px;">
      <input id="vane-shield-rule-input" class="text-input" type="text" placeholder="domain.com, ||domain.com^, @@allow.com, or /tracker.js" aria-label="Add custom shield filter rule">
      <button type="submit" class="btn-primary">Add Rule</button>
    </form>
    {custom_rules_html}
  </section>
  {cosmetic_html}
  <section class="group">
    <h2 class="group-title">Live Blocked Request Log</h2>
    {log_html}
  </section>
</main>"#,
        vane_logo_svg(36),
        if data.shield_enabled { "Shield On" } else { "Shield Paused" },
        page_nav("vane://shield"),
        data.blocked_total,
        data.shield_ads_blocked,
        data.shield_trackers_blocked,
        data.shield_popups_blocked,
        data.shield_site_rows.len(),
    );
    ("Vane Shield".to_string(), page_shell("Vane Shield", data, &body))
}

fn build_captures(data: &InternalPageData) -> (String, String) {
    let mut cards = String::new();
    let mut total_bytes: u64 = 0;
    for cap in data.captures.iter().rev() {
        total_bytes = total_bytes.saturating_add(cap.size_bytes);
        let fmt_up = cap.format.to_ascii_uppercase();
        let mode_lbl = match cap.mode.as_str() {
            "full" => "Full Page",
            "region" => "Region",
            _ => "Visible",
        };
        let dims = if cap.width > 0 && cap.height > 0 {
            format!("{} × {}", cap.width, cap.height)
        } else {
            mode_lbl.to_string()
        };
        let kb = (cap.size_bytes as f64 / 1024.0).max(1.0);
        let sz = if kb >= 1024.0 {
            format!("{:.1} MB", kb / 1024.0)
        } else {
            format!("{:.0} KB", kb)
        };
        let host = host_label(&cap.source_url);
        let title = html_escape(&cap.title);
        let path_esc = html_escape(&cap.file_path);
        let id_esc = html_escape(&cap.id);
        let is_pdf = cap.format.eq_ignore_ascii_case("pdf");
        let thumb_uri = if !is_pdf {
            crate::capture::build_capture_thumbnail_data_uri(
                std::path::Path::new(&cap.file_path),
                420,
            )
        } else {
            None
        };
        let grad = match cap.format.as_str() {
            "jpeg" => "linear-gradient(145deg, rgba(225,29,72,0.34), rgba(180,83,9,0.28), rgba(15,23,42,0.62))",
            "pdf" => "linear-gradient(145deg, rgba(16,185,129,0.28), rgba(15,118,110,0.32), rgba(15,23,42,0.64))",
            _ => "linear-gradient(145deg, rgba(14,165,233,0.30), rgba(37,99,235,0.28), rgba(15,23,42,0.62))",
        };
        let thumb_inner = if let Some(ref uri) = thumb_uri {
            format!(r#"<img src="{uri}" loading="lazy" alt="{title}" />"#)
        } else if is_pdf {
            r#"<div class="cap-thumb-doc"><svg width="28" height="28" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/><path d="M8 13h8M8 17h5"/></svg><span>PDF Document</span></div>"#.to_string()
        } else {
            format!(r#"<div class="cap-thumb-doc"><span>{fmt_up}</span></div>"#)
        };
        let studio_btn = if is_pdf {
            format!(r#"<button type="button" class="btn-ghost" data-cmd="vane:capture_pdf_studio:{path_esc}">PDF Studio</button>"#)
        } else {
            format!(r#"<button type="button" class="btn-ghost" data-cmd="vane:capture_copy:{path_esc}">Copy</button>"#)
        };
        let lb_attr = if thumb_uri.is_some() {
            format!(r#"data-lb-title="{title}" data-lb-path="{path_esc}""#)
        } else {
            String::new()
        };
        cards.push_str(&format!(
            r#"<article class="cap-card" data-fmt="{fmt_lc}" data-search="{search_lc}">
  <div class="cap-thumb" style="background:{grad};" {lb_attr}>
    {thumb_inner}
    <div class="cap-badges">
      <span class="cap-badge">{mode_lbl}</span>
      <span class="cap-badge">{fmt_up}</span>
    </div>
  </div>
  <div class="cap-body">
    <div class="cap-title" title="{title}">{title}</div>
    <div class="cap-meta">{dims} · {sz} · {host}</div>
    <div class="cap-actions">
      <button type="button" class="btn-primary" data-cmd="vane:capture_open:{path_esc}">Open</button>
      {studio_btn}
      <button type="button" class="btn-ghost" data-cmd="vane:capture_folder:{path_esc}">Folder</button>
      <button type="button" class="btn-ghost" data-cmd="vane:capture_delete:{id_esc}">Delete</button>
    </div>
  </div>
</article>"#,
            fmt_lc = html_escape(&cap.format.to_ascii_lowercase()),
            search_lc = html_escape(&format!("{} {} {} {}", cap.title, cap.source_url, cap.format, mode_lbl).to_ascii_lowercase()),
        ));
    }
    let total_mb = total_bytes as f64 / (1024.0 * 1024.0);
    let storage_lbl = if total_mb >= 1.0 {
        format!("{total_mb:.1} MB")
    } else {
        format!("{:.0} KB", (total_bytes as f64 / 1024.0).max(0.0))
    };
    if cards.is_empty() {
        cards.push_str(
            r#"<div class="cap-empty"><strong>No captures saved yet</strong>Press Ctrl+Shift+S or click Vane Capture in the sidebar to save a visible screen, cropped region, or full-page PDF.</div>"#,
        );
    }
    let body = format!(
        r#"<main class="page-wrap">
  <header class="page-header">
    <div>
      <h1 class="page-title">Vane Capture</h1>
      <p class="page-sub">{count} saved locally · {storage_lbl}</p>
    </div>
    <div class="page-actions">
      <button type="button" class="btn-primary" data-cmd="vane:capture_start">New Capture</button>
      <button type="button" class="btn-ghost" data-cmd="vane:capture_open_dir">Open Folder</button>
      <button type="button" class="btn-ghost" data-cmd="vane:capture_clear">Clear List</button>
    </div>
  </header>
  {nav}
  <section class="group">
    <div class="cap-toolbar">
      <input id="cap-search" class="cap-search" type="search" placeholder="Search captures by title, site, or format..." aria-label="Search captures" />
      <div class="cap-filters">
        <button type="button" class="chip cap-filter active" data-f="all">All</button>
        <button type="button" class="chip cap-filter" data-f="png">PNG</button>
        <button type="button" class="chip cap-filter" data-f="jpeg">JPEG</button>
        <button type="button" class="chip cap-filter" data-f="pdf">PDF</button>
      </div>
    </div>
    <div class="cap-grid">{cards}</div>
  </section>
</main>
<div id="cap-lightbox" class="cap-lightbox" role="dialog" aria-modal="true" aria-label="Capture preview">
  <img id="cap-lb-img" alt="Capture preview" />
  <div class="cap-lb-bar">
    <span id="cap-lb-title"></span>
    <button type="button" class="btn-ghost" id="cap-lb-open">Open File</button>
    <button type="button" class="btn-primary" id="cap-lb-close">Close</button>
  </div>
</div>
<script>
(function(){{
  let curF = 'all';
  const qEl = document.getElementById('cap-search');
  const lb = document.getElementById('cap-lightbox');
  const lbImg = document.getElementById('cap-lb-img');
  const lbTitle = document.getElementById('cap-lb-title');
  const lbOpen = document.getElementById('cap-lb-open');
  const lbClose = document.getElementById('cap-lb-close');
  function applyFilter(){{
    const q = (qEl ? qEl.value : '').trim().toLowerCase();
    document.querySelectorAll('.cap-card').forEach(function(el){{
      const okF = curF === 'all' || el.getAttribute('data-fmt') === curF;
      const okQ = !q || (el.getAttribute('data-search') || '').indexOf(q) !== -1;
      el.style.display = (okF && okQ) ? '' : 'none';
    }});
  }}
  if (qEl) qEl.addEventListener('input', applyFilter);
  document.querySelectorAll('.cap-filter').forEach(function(btn){{
    btn.addEventListener('click', function(){{
      curF = btn.getAttribute('data-f') || 'all';
      document.querySelectorAll('.cap-filter').forEach(function(b){{ b.classList.toggle('active', b === btn); }});
      applyFilter();
    }});
  }});
  document.querySelectorAll('.cap-thumb[data-lb-path]').forEach(function(el){{
    el.addEventListener('click', function(){{
      const img = el.querySelector('img');
      if (!img || !lb || !lbImg) return;
      lbImg.src = img.src;
      if (lbTitle) lbTitle.textContent = el.getAttribute('data-lb-title') || '';
      if (lbOpen) lbOpen.setAttribute('data-cmd', 'vane:capture_open:' + (el.getAttribute('data-lb-path') || ''));
      lb.classList.add('open');
    }});
  }});
  function closeLb(){{ if (lb) lb.classList.remove('open'); }}
  if (lbClose) lbClose.addEventListener('click', closeLb);
  if (lb) lb.addEventListener('click', function(ev){{ if (ev.target === lb) closeLb(); }});
  window.addEventListener('keydown', function(ev){{ if (ev.key === 'Escape') closeLb(); }});
}})();
</script>"#,
        count = data.captures.len(),
        nav = page_nav("vane://captures"),
    );
    ("Vane Capture".to_string(), page_shell("Vane Capture", data, &body))
}

pub fn build_internal_page_html(url: &str, data: &InternalPageData) -> (String, String) {
    match url.trim().to_ascii_lowercase().as_str() {
        "vane://shield" => build_shield_dashboard(data),
        "vane://extensions" => build_extensions(data),
        "vane://history" => build_history(data),
        "vane://downloads" => build_downloads(data),
        "vane://captures" => build_captures(data),
        "vane://inspector" => build_inspector(data),
        "vane://settings" => build_settings(data),
        "vane://pdf" => {
            if data.pdf_studio_enabled {
                build_pdf_studio(data)
            } else {
                (
                    "Vane PDF Studio Disabled".to_string(),
                    page_shell(
                        "Vane PDF Studio",
                        data,
                        r#"<main class="page-wrap"><section class="group"><h2 class="group-title">Vane PDF Studio is Off</h2><div class="row"><div><p class="row-title">Disabled in Settings &rarr; Tabs &amp; Performance</p><p class="row-sub">Turn Vane PDF Studio back on to open, annotate, and edit PDF files inside Vane.</p></div></div></section></main>"#,
                    ),
                )
            }
        }
        "vane://vault" => build_vault_page(data),
        "vane://notes" => build_notes_page(data),
        _ => build_newtab(data),
    }
}

#[cfg(test)]
pub(crate) fn tests_sample_data() -> InternalPageData {
    tests::sample_data()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn sample_data() -> InternalPageData {
        InternalPageData {
            dark_mode: false,
            accent_name: "Cloud".to_string(),
            frame_bg_hex: "#E6EEFA".to_string(),
            canvas_hex: "#FFFFFF".to_string(),
            surface_hex: "#DBE6F7".to_string(),
            border_hex: "#C2D1E8".to_string(),
            ink_hex: "#142036".to_string(),
            muted_hex: "#425573".to_string(),
            accent_hex: "#3B6CF5".to_string(),
            accent_soft_hex: "rgba(59,108,245,0.14)".to_string(),
            webview2_version: "159.0.0.1".to_string(),
            search_engine_id: "google".to_string(),
            dns_provider_id: "cloudflare".to_string(),
            dns_provider_label: "Cloudflare (1.1.1.1)".to_string(),
            send_dnt: true,
            block_third_party_cookies: true,
            enable_drm: true,
            show_media_pill: true,
            ublock_active: true,
            private_tab_count: 0,
            is_private: false,
            proxy_active: false,
            startup_mode_id: "restore".to_string(),
            show_newtab_pins: true,
            show_newtab_recent: true,
            download_dir: "C:\\Downloads".to_string(),
            shield_enabled: true,
            blocked_total: 12,
            custom_blocked_hosts: vec!["ads.example".to_string()],
            zoom_pct: 100,
            idle_suspend_secs: 300,
            tab_count: 3,
            suspended_count: 1,
            bookmarks: vec![("<Script>".to_string(), "https://example.com/?a=1&b=2".to_string())],
            extensions: vec![ExtensionCardData {
                id: "vane-badge".to_string(),
                cws_id: String::new(),
                name: "Vane Badge".to_string(),
                version: "1.0.0".to_string(),
                mv_label: "MV3".to_string(),
                description: "Sample test extension".to_string(),
                enabled: true,
                pinned: false,
                patterns: "https://example.com/*".to_string(),
                permissions: String::new(),
                icon_data_uri: String::new(),
                folder_path: "C:\\extensions\\vane-badge".to_string(),
                has_service_worker: false,
                has_dashboard: false,
                risk_level: "low".to_string(),
                risk_summary: "Low Access: minimal permissions".to_string(),
            }],
            ext_developer_mode: true,
            ext_pin_new_to_toolbar: true,
            history: vec![(
                "Rust Lang".to_string(),
                "https://www.rust-lang.org/".to_string(),
                1700000000,
            )],
            downloads: vec![(
                1,
                "vane-setup.zip".to_string(),
                "https://example.com/vane-setup.zip".to_string(),
                "C:\\Downloads\\vane-setup.zip".to_string(),
                "Completed".to_string(),
                1700000000,
                2_457_600,
            )],
            download_progress: std::collections::HashMap::new(),
            main_pid: 1234,
            main_ram_mb: 42.5,
            child_process_count: 4,
            child_ram_mb: 180.0,
            engine_backend_id: "webview2".to_string(),
            engine_status_summary: "vEngine (159.0.0.1) active · 10 vModulo subsystems running.".to_string(),
            cef_available: false,
            cef_runtime_dir: "C:\\Vane\\runtime\\cef".to_string(),
            news_feed_mode_id: "partial".to_string(),
            news_items: vec![(
                "Sample Tech Story".to_string(),
                "https://example.com/tech".to_string(),
                "Ars Technica".to_string(),
                "Tech".to_string(),
                "25 Dec".to_string(),
                "https://cdn.example.com/thumb.jpg".to_string(),
            )],
            newtab_wallpaper_css: String::new(),
            newtab_wallpaper_id: String::new(),
            adblock_auto_update: true,
            adblock_can_install: false,
            custom_accent_hex: String::new(),
            ask_download_location: false,
            auto_pip_on_switch: true,
            audio_boost_pct: 150,
            audio_spatial_mode_id: "spatial_3d".to_string(),
            quick_search_show_history: true,
            quick_search_site_default: true,
            adblock_update_status: "Up to date (v2026.1201.0)".to_string(),
            adblock_update_url: "https://chromewebstore.google.com/detail/ublock-origin-lite/ddkjiahejlhfcafbddmgiahcphecmpfh".to_string(),
            adblock_update_available: false,
            news_region: "global".to_string(),
            news_category: "all".to_string(),
            wallpaper_photos: vec![(
                "bing-1".to_string(),
                "Alpine Lake".to_string(),
                "https://www.bing.com/th?id=OHR.Alpine_1920x1080.jpg".to_string(),
            )],
            wallpaper_auto_switch: "off".to_string(),
            auto_recover_tabs: true,
            custom_sidebar_hex: String::new(),
            custom_tab_hex: String::new(),
            custom_handle_hex: String::new(),
            enable_privacy_report: true,
            enable_vane_ai: true,
            enable_vane_acoustics: true,
            enable_tab_previews: true,
            enable_universal_search: true,
            enable_smart_memory: true,
            pdf_studio_enabled: true,
            ext_progress_state: String::new(),
            ext_progress_pct: 0,
            button_material_id: "liquid_glass".to_string(),
            liquid_glass_clear_lens: false,
            captures: vec![vane_core::CaptureEntry {
                id: "cap_sample".to_string(),
                title: "Example Capture".to_string(),
                source_url: "https://example.com".to_string(),
                mode: "visible".to_string(),
                format: "png".to_string(),
                file_path: "C:\\Vane\\sample.png".to_string(),
                width: 1280,
                height: 720,
                size_bytes: 204800,
                timestamp_ms: 1_700_000_000_000,
            }],
            ext_progress_msg: String::new(),
            top_blocked_domains: vec![("doubleclick.net".to_string(), 8), ("googlesyndication.com".to_string(), 4)],
            notes_json: String::new(),
            newtab_card_style: "glass".to_string(),
            nt_search_opacity: 94,
            nt_search_blur: 24,
            nt_card_opacity: 84,
            nt_card_blur: 20,
            nt_news_opacity: 88,
            nt_news_blur: 18,
            vengine_render_mode: "Hybrid Migration".to_string(),
            native_tab_count: 0,
            veil_search_engine_id: "startpage".to_string(),
            veil_custom_search_url: "https://searx.be/search?q={query}".to_string(),
            veil_region_id: "ch".to_string(),
            veil_proxy_url: String::new(),
            shield_default_mode: 2,
            shield_ads_blocked: 8,
            shield_trackers_blocked: 4,
            shield_popups_blocked: 1,
            shield_custom_blocked: 0,
            shield_custom_rules: vec!["ads.example.com".to_string()],
            shield_site_rows: vec![("example.com".to_string(), Some(2), [8, 4, 1, 0])],
            shield_cosmetic_rows: vec![("example.com".to_string(), vec![".ad-banner".to_string()])],
            shield_recent_blocks: vec![(
                "doubleclick.net".to_string(),
                "https://doubleclick.net/ad.js".to_string(),
                "Ads".to_string(),
                "builtin:ads".to_string(),
            )],
            cef_extensions_restart_needed: false,
        }
    }

    #[test]
    fn builds_and_escapes_all_internal_pages() {
        let data = sample_data();

        let (t_new, html_new) = build_internal_page_html("vane://newtab", &data);
        assert_eq!(t_new, "New Tab");
        assert!(html_new.contains("&lt;Script&gt;"));
        assert!(!html_new.contains("<Script>"));
        assert!(html_new.contains("vane_search:"));
        assert!(!html_new.contains("<h1 class=\"wordmark\">Vane</h1>"));
        assert!(html_new.contains("Media Insights"));
        assert!(html_new.contains("Sample Tech Story"));
        assert!(html_new.contains("prefers-reduced-motion"));
        assert!(!html_new.contains("metric-val"));
        assert!(!html_new.contains("theporndudes.com"));

        let (t_insp, html_insp) = build_internal_page_html("vane://inspector", &data);
        assert_eq!(t_insp, "Runtime Inspector");
        assert!(html_insp.contains("VaneOS · vEngine Inspector"));
        assert!(html_insp.contains("VaneOS"));
        assert!(html_insp.contains("vModulo"));
        assert!(html_insp.contains("vRenderM"));
        assert!(html_insp.contains("vElements"));
        assert!(html_insp.contains("vMedia"));
        assert!(html_insp.contains("vAudio"));
        assert!(html_insp.contains("vMotion"));
        assert!(!html_insp.contains("WebView2"));
        assert!(!html_insp.contains("Chromium"));
        assert!(html_insp.contains("PID 1234"));
        assert!(html_insp.contains("vane-app"));
        assert!(html_insp.contains("159.0.0.1"));

        let (t_ext, html_ext) = build_internal_page_html("vane://extensions", &data);
        assert_eq!(t_ext, "Extensions");
        assert!(html_ext.contains("Vane Badge"));
        assert!(html_ext.contains("ext_toggle:vane-badge"));

        let (t_hist, html_hist) = build_internal_page_html("vane://history", &data);
        assert_eq!(t_hist, "History");
        assert!(html_hist.contains("Rust Lang"));
        assert!(html_hist.contains("clear_history"));
        assert!(html_hist.contains("delete_history:"));

        let (t_dl, html_dl) = build_internal_page_html("vane://downloads", &data);
        assert_eq!(t_dl, "Downloads");
        assert!(html_dl.contains("vane-setup.zip"));
        assert!(html_dl.contains("clear_downloads"));
        assert!(html_dl.contains("dl-deleted"));
        assert!(html_dl.contains("dl_open_folder"));

        let tmp_file = std::env::temp_dir().join(format!("vane_dl_test_{}.txt", std::process::id()));
        std::fs::write(&tmp_file, b"ok").unwrap();
        let mut live_data = data.clone();
        live_data.downloads[0].3 = tmp_file.to_string_lossy().to_string();
        let (_, html_dl_live) = build_internal_page_html("vane://downloads", &live_data);
        assert!(html_dl_live.contains("dl_open:1"));
        assert!(html_dl_live.contains("dl_reveal:1"));
        let _ = std::fs::remove_file(&tmp_file);

        let (t_set, html_set) = build_internal_page_html("vane://settings", &data);
        assert_eq!(t_set, "Settings");
        assert!(html_set.contains("159.0.0.1"));
        assert!(html_set.contains("search_engine:duckduckgo"));
        assert!(html_set.contains("accent:blossom"));
        assert!(html_set.contains("shield_toggle"));
    }

    #[test]
    fn shield_and_veil_pages_render_cleanly() {
        let mut data = sample_data();
        let (t_shield, html_shield) = build_internal_page_html("vane://shield", &data);
        assert_eq!(t_shield, "Vane Shield");
        assert!(html_shield.contains("Vane Shield Dashboard"));
        assert!(html_shield.contains("shield_default_mode:3"));
        assert!(html_shield.contains("ads.example.com"));
        assert!(html_shield.contains(".ad-banner"));
        assert!(html_shield.contains("shield_allow_host:doubleclick.net"));

        data.is_private = true;
        let (t_veil, html_veil) = build_internal_page_html("vane://newtab", &data);
        assert_eq!(t_veil, "Veil Tab");
        assert!(html_veil.contains("Vane Veil"));
        assert!(html_veil.contains("Vane Veil Active"));
        assert!(html_veil.contains("Search Google or enter website"));
        assert!(!html_veil.contains("veil_region:"));
        assert!(!html_veil.contains("Veil Network &amp; Virtual Location"));
        assert!(!html_veil.contains("InPrivate"));
        assert!(!html_veil.contains("Private Browsing"));
        assert!(html_veil.contains(".newtab-wrap.is-private.card-glass"));
        assert!(html_veil.contains("https://theporndudes.com/"));
        assert!(html_veil.contains("ThePornDudes"));
    }

    #[test]
    fn internal_pages_meet_vane_design_invariants() {
        let data = sample_data();
        for url in [
            "vane://newtab",
            "vane://history",
            "vane://downloads",
            "vane://captures",
            "vane://extensions",
            "vane://settings",
            "vane://inspector",
            "vane://shield",
            "vane://pdf",
            "vane://notes",
        ] {
            let (_title, html) = build_internal_page_html(url, &data);
            assert!(
                html.contains("prefers-reduced-motion"),
                "{url} missing prefers-reduced-motion"
            );
            assert!(
                !html.contains(" — "),
                "{url} contains prose em dash"
            );
            let bad_sub11 = [
                format!("font-size:{}px", 9),
                format!("font-size: {}px", 9),
                format!("font-size:{}px", 10),
                format!("font-size: {}px", 10),
                format!("font-size:10.{}px", 2),
                format!("font-size: 10.{}px", 2),
                format!("font-size:10.{}px", 5),
                format!("font-size: 10.{}px", 5),
                format!("font-size: 10.{}px", 8),
            ];
            for pat in &bad_sub11 {
                assert!(
                    !html.contains(pat.as_str()),
                    "{url} contains sub-11px font-size ({pat})"
                );
            }
        }
        // Circular icon controls must stay 999px across ALL 5 material themes
        for mat in ["liquid_glass", "windows_mica", "windows_fluent", "opaque_matte", "material_you"] {
            let mut d = sample_data();
            d.button_material_id = mat.to_string();
            let (_t, html) = build_internal_page_html("vane://newtab", &d);
            assert!(
                html.contains(".vane-go,\n.customize-btn,\n.news-ctrl-btn {\n  border-radius: 999px !important;"),
                "circular controls rule missing for {mat}"
            );
            assert!(html.contains("vane-lg-refract"), "missing SVG optical filter hook for {mat}");
            assert!(html.contains("html[data-material=\"windows_mica\"]"), "missing windows_mica rules for {mat}");
            assert!(
                !html.contains("html[data-material=\"windows_fluent\"] .vane-go {\n  border-radius: 6px"),
                "windows_fluent must not square .vane-go"
            );
            assert!(
                !html.contains("html[data-material=\"windows_mica\"] .vane-go {\n  border-radius: 6px"),
                "windows_mica must not square .vane-go"
            );
            assert!(
                !html.contains("html[data-material=\"opaque_matte\"] .vane-go {\n  border-radius: 8px"),
                "opaque_matte must not square .vane-go"
            );
        }
    }

    #[test]
    fn history_guards_action_buttons_and_optical_materials_have_snell_and_acrylic() {
        let d = sample_data();
        let (_t, hist_html) = build_internal_page_html("vane://history", &d);
        let guard_pos = hist_html
            .find("[data-del-hist], [data-open-new]")
            .expect("missing history action guard");
        let nav_pos = hist_html
            .find("ev.target.closest(\"[data-nav]\")")
            .expect("missing history data-nav delegation");
        assert!(
            guard_pos < nav_pos,
            "history action guard must execute before [data-nav] delegation"
        );

        let mut lg = sample_data();
        lg.button_material_id = "liquid_glass".to_string();
        let (_t2, lg_html) = build_internal_page_html("vane://newtab", &lg);
        assert!(lg_html.contains("installSnellRefractionMap"));
        assert!(lg_html.contains("<feColorMatrix in=\"dispR\""));
        assert!(lg_html.contains("<feColorMatrix in=\"dispG\""));
        assert!(lg_html.contains("<feColorMatrix in=\"dispB\""));
        assert!(lg_html.contains("blur(30px) saturate(125%)"));
        assert!(lg_html.contains("feTurbulence"));
    }

    #[test]
    fn newtab_customize_top_right_and_clean_privacy_strip() {
        let d = sample_data();
        let (_t, html) = build_internal_page_html("vane://newtab", &d);
        assert!(
            html.contains(".customize-btn {\n  position: fixed;\n  top: 16px;\n  right: 18px;"),
            "customize trigger must anchor top-right"
        );
        assert!(
            !html.contains("\n  bottom: 18px;"),
            "customize trigger must not anchor bottom-right over Media Insights"
        );
        assert!(
            html.contains(".customize-pop {\n  display: none;\n  position: fixed;\n  top: 62px;\n  right: 18px;"),
            "customize popover must open downward from top-right"
        );
        assert!(
            !html.contains("\n  bottom: 64px;"),
            "customize popover must not overlap Media Insights controls"
        );
        assert!(
            !html.contains("Vane Shield (VaneSDK)"),
            "Privacy Report must not expose internal SDK jargon"
        );
    }

    #[test]
    fn liquid_glass_uses_rea_snell_146_specular_rim_and_wave_physics() {
        let mut d = sample_data();
        d.button_material_id = "liquid_glass".to_string();
        let (_t, html) = build_internal_page_html("vane://newtab", &d);
        assert!(html.contains("1 / 1.46"), "expected exact REA Snell IOR 1.46");
        assert!(html.contains("--vane-lg-spec"), "expected directional Fresnel specular rim overlay");
        assert!(html.contains("--lg-fringe"), "expected elliptical press release wave fringe");
        assert!(html.contains("updatePlaybackRate"), "expected Web Animations playback-rate hover hook");
    }

    #[test]
    fn liquid_glass_supports_frosted_light_smoked_dark_and_clear_lens() {
        let mut light = sample_data();
        light.dark_mode = false;
        light.button_material_id = "liquid_glass".to_string();
        light.liquid_glass_clear_lens = false;
        let (_t1, light_html) = build_internal_page_html("vane://newtab", &light);
        assert!(light_html.contains(r#"data-theme="light" data-material="liquid_glass" data-glass-lens="crystal""#));
        assert!(light_html.contains("rgba(255, 255, 255, 0.80) !important"));

        let mut dark = sample_data();
        dark.dark_mode = true;
        dark.button_material_id = "liquid_glass".to_string();
        dark.liquid_glass_clear_lens = false;
        let (_t2, dark_html) = build_internal_page_html("vane://newtab", &dark);
        assert!(dark_html.contains(r#"data-theme="dark" data-material="liquid_glass" data-glass-lens="crystal""#));
        assert!(dark_html.contains("rgba(18, 22, 34, 0.68) !important"));

        let mut clear = sample_data();
        clear.button_material_id = "liquid_glass".to_string();
        clear.liquid_glass_clear_lens = true;
        let (_t3, clear_html) = build_internal_page_html("vane://newtab", &clear);
        assert!(clear_html.contains(r#"data-glass-lens="clear""#));
        assert!(clear_html.contains(r#"html[data-material="liquid_glass"][data-glass-lens="clear"]"#));
    }
}
