#[derive(Debug, Clone)]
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
    /// `(id, name, version_label, enabled, patterns)`
    pub extensions: Vec<(String, String, String, bool, String)>,
    /// `(title, url, timestamp_secs)`
    pub history: Vec<(String, String, u64)>,
    /// `(id, filename, url, path, status_label, timestamp_secs, size_bytes)`
    pub downloads: Vec<(u64, String, String, String, String, u64, u64)>,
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

/// Approved Concept B — Compass Cut SVG inside a crisp rounded porcelain squircle.
fn vane_logo_svg(size: u32) -> String {
    format!(
        r##"<svg width="{size}" height="{size}" viewBox="0 0 256 256" fill="none" xmlns="http://www.w3.org/2000/svg" aria-label="Vane logo">
  <rect x="10" y="10" width="236" height="236" rx="54" fill="#FFFFFF" stroke="#CBD5E1" stroke-width="5"/>
  <path fill="#151D33" d="M 52.00 62.00 L 91.65 62.00 L 128.00 124.96 L 137.91 107.79 L 167.65 124.96 L 128.00 193.64 Z"/>
  <path fill="#2563EB" d="M 164.35 62.00 L 204.00 62.00 L 175.91 110.65 L 146.17 93.48 Z"/>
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
    let accent_on = if data.dark_mode { "#0F1524" } else { "#FFFFFF" };
    let shield_green = if data.dark_mode { "#3DCF91" } else { "#158052" };
    let warn_col = if data.dark_mode { "#F5B342" } else { "#B46905" };
    let err_col = if data.dark_mode { "#F46A72" } else { "#C82836" };
    let vars = format!(
        "--frame:{};--canvas:{};--surface:{};--border:{};--ink:{};--muted:{};--accent:{};--accent-soft:{};--accent-on:{};--green:{};--warn:{};--err:{};",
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
        err_col
    );
    let theme_attr = if data.dark_mode { "dark" } else { "light" };
    format!(
        r#"<!DOCTYPE html>
<html lang="en" data-theme="{theme_attr}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{escaped_title}</title>
<style>
:root {{ {vars} }}
* {{ box-sizing: border-box; }}
::selection {{ background: var(--accent-soft); color: var(--ink); }}
::-webkit-scrollbar {{ width: 9px; height: 9px; }}
::-webkit-scrollbar-track {{ background: transparent; }}
::-webkit-scrollbar-thumb {{ background: var(--border); border-radius: 999px; border: 2px solid transparent; background-clip: content-box; }}
::-webkit-scrollbar-thumb:hover {{ background: var(--muted); border: 2px solid transparent; background-clip: content-box; }}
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
.newtab-inner {{
  width: 100%;
  max-width: 720px;
  display: flex;
  flex-direction: column;
  align-items: center;
  position: relative;
  z-index: 2;
  animation: ntEnter 320ms cubic-bezier(0.22, 1, 0.36, 1) both;
}}
.newtab-wide {{
  width: 100%;
  max-width: min(1360px, 94vw);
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
  .newtab-inner, .newtab-wide {{ animation: none !important; }}
  * {{ transition-duration: 0.01ms !important; }}
}}
.nt-search-wrap {{
  width: 100%;
  position: relative;
  z-index: 20;
}}
.nt-dropdown {{
  position: absolute;
  top: calc(100% + 8px);
  left: 0;
  right: 0;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  box-shadow: 0 18px 42px rgba(10, 14, 24, 0.18);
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
  border-radius: 10px;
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
/* Clean solid Apple pill search input (no glassmorphism) */
.search-form {{
  width: 100%;
  max-width: 580px;
  height: 50px;
  display: flex;
  align-items: center;
  gap: 10px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 9999px;
  padding: 5px 7px 5px 18px;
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
.safari-go {{
  width: 36px;
  height: 36px;
  border-radius: 9999px;
  background: var(--accent);
  color: var(--accent-on);
  border: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 120ms cubic-bezier(0.2, 0, 0, 1), opacity 90ms ease;
}}
.safari-go:hover {{
  opacity: 0.90;
}}
.safari-go:active {{
  transform: scale(0.95);
}}
.safari-section {{
  width: 100%;
  margin-top: 40px;
  text-align: left;
}}
.safari-section-title {{
  font-size: 15px;
  font-weight: 600;
  letter-spacing: -0.018em;
  color: var(--nt-ink);
  margin: 0 0 12px;
  padding: 0 2px;
}}
/* Crisp solid Apple utility tiles (no blur, no shadow spam) */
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
  border-radius: 18px;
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
  border-radius: 7px;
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
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 18px;
  padding: 16px 18px;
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
  border-radius: 10px;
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
  background: transparent;
  color: var(--accent);
  border: 1px solid var(--accent);
  border-radius: 9999px;
  padding: 6px 14px;
  font-size: 12.5px;
  font-weight: 400;
  cursor: pointer;
  white-space: nowrap;
  transition: transform 120ms cubic-bezier(0.2, 0, 0, 1), background 120ms ease;
}}
.glass-pill:hover {{
  background: var(--accent-soft);
}}
.glass-pill:active {{
  transform: scale(0.95);
}}
/* Apple grouped/inset list for Recently Visited (per ios.md) */
.recent-list {{
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 18px;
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
  border-radius: 7px;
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
  border: none;
  border-radius: 9999px;
  padding: 9px 20px;
  font-size: 13.5px;
  font-weight: 600;
  cursor: pointer;
  transition: opacity 90ms ease-out, transform 120ms cubic-bezier(0.2, 0, 0, 1);
}}
.btn-primary:hover {{
  opacity: 0.90;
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
  max-width: 820px;
  margin: 0 auto;
  padding: 40px 28px 64px;
}}
body.safari-page {{
  background: #F5F5F7;
  color: #1D1D1F;
}}
html[data-theme="dark"] body.safari-page {{
  background: #1D1D1F;
  color: #F5F5F7;
}}
.sf-card {{
  background: #FFFFFF;
  border: 1px solid rgba(0, 0, 0, 0.08);
  border-radius: 16px;
  overflow: hidden;
}}
html[data-theme="dark"] .sf-card {{
  background: #272729;
  border-color: rgba(255, 255, 255, 0.10);
}}
.sf-row {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 13px 16px;
  border-bottom: 1px solid rgba(0, 0, 0, 0.06);
}}
html[data-theme="dark"] .sf-row {{
  border-bottom-color: rgba(255, 255, 255, 0.07);
}}
.sf-row:last-child {{
  border-bottom: none;
}}
.news-grid {{
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 14px;
}}
@media (max-width: 1180px) {{
  .news-grid {{ grid-template-columns: repeat(3, minmax(0, 1fr)); }}
}}
@media (max-width: 860px) {{
  .news-grid {{ grid-template-columns: repeat(2, minmax(0, 1fr)); }}
}}
@media (max-width: 560px) {{
  .news-grid {{ grid-template-columns: 1fr; }}
}}
.news-card {{
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 10px;
  background: var(--nt-tile);
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  padding: 14px 16px;
  text-align: left;
  cursor: pointer;
  color: var(--nt-ink);
  transition: border-color 120ms ease, transform 120ms cubic-bezier(0.2, 0, 0, 1);
}}
.news-card:hover {{
  border-color: var(--accent);
  transform: translateY(-1px);
}}
.news-title {{
  font-size: 13.5px;
  font-weight: 600;
  line-height: 1.38;
  letter-spacing: -0.012em;
  margin: 0;
  color: var(--nt-ink);
}}
.news-meta {{
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  font-size: 11.5px;
  color: var(--nt-muted);
}}
.news-cat {{
  display: inline-block;
  padding: 2px 8px;
  border-radius: 999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 10.8px;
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
  background: var(--nt-tile, var(--canvas));
  color: var(--nt-ink, var(--ink));
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.10);
  font-weight: 600;
}}
.customize-btn {{
  position: fixed;
  right: 18px;
  bottom: 16px;
  background: var(--nt-tile);
  color: var(--nt-ink);
  border: 1px solid var(--nt-line);
  border-radius: 999px;
  padding: 7px 14px;
  font-size: 12px;
  font-weight: 500;
  display: inline-flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
}}
.customize-btn:hover {{
  border-color: var(--accent);
}}
.customize-pop {{
  display: none;
  position: fixed;
  right: 18px;
  bottom: 54px;
  width: 268px;
  background: var(--nt-tile);
  color: var(--nt-ink);
  border: 1px solid var(--nt-line);
  border-radius: 16px;
  padding: 14px;
  box-shadow: 0 10px 28px rgba(0, 0, 0, 0.16);
  z-index: 50;
}}
.customize-pop.open {{
  display: block;
}}
.news-hero {{
  width: 100%;
  height: 138px;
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
  gap: 6px;
  width: 100%;
}}
.wp-chip {{
  height: 32px;
  border-radius: 8px;
  border: 2px solid transparent;
  cursor: pointer;
  font-size: 10.5px;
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
.wp-photo-btn {{
  position: relative;
  height: 46px;
  border-radius: 9px;
  border: 2px solid var(--border);
  overflow: hidden;
  padding: 0;
  cursor: pointer;
  background: var(--surface-alt);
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
.news-mag-top {{
  display: grid;
  grid-template-columns: minmax(0, 1.55fr) minmax(0, 1fr);
  gap: 12px;
  margin-bottom: 12px;
}}
@media (max-width: 720px) {{
  .news-mag-top {{
    grid-template-columns: 1fr;
  }}
}}
.news-carousel {{
  position: relative;
  border-radius: 16px;
  overflow: hidden;
  background: #141821;
  min-height: 240px;
  border: 1px solid var(--border);
}}
.nc-slide {{
  position: absolute;
  inset: 0;
  opacity: 0;
  pointer-events: none;
  transition: opacity 260ms ease;
  cursor: pointer;
  border: 0;
  padding: 0;
  width: 100%;
  height: 100%;
  text-align: left;
  background: #141821;
}}
.nc-slide.active {{
  opacity: 1;
  pointer-events: auto;
}}
.nc-slide img {{
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}}
.nc-scrim {{
  position: absolute;
  inset: 0;
  background: linear-gradient(180deg, rgba(10,14,22,0.05) 30%, rgba(10,14,22,0.86) 100%);
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  padding: 16px 18px 28px;
}}
.nc-badge {{
  display: inline-block;
  align-self: flex-start;
  font-size: 10.5px;
  font-weight: 600;
  color: #FFFFFF;
  background: rgba(37,99,235,0.88);
  border-radius: 999px;
  padding: 2px 8px;
  margin-bottom: 6px;
}}
.nc-title {{
  color: #FFFFFF;
  font-size: 17px;
  font-weight: 700;
  line-height: 1.28;
  margin: 0 0 4px;
  text-shadow: 0 1px 4px rgba(0,0,0,0.45);
}}
.nc-meta {{
  color: rgba(255,255,255,0.84);
  font-size: 11.5px;
}}
.nc-arrow {{
  position: absolute;
  top: 50%;
  transform: translateY(-50%);
  width: 30px;
  height: 30px;
  border-radius: 999px;
  border: 1px solid rgba(255,255,255,0.28);
  background: rgba(15,20,30,0.68);
  color: #FFFFFF;
  font-size: 15px;
  cursor: pointer;
  z-index: 3;
  display: flex;
  align-items: center;
  justify-content: center;
}}
.nc-arrow.prev {{ left: 10px; }}
.nc-arrow.next {{ right: 10px; }}
.nc-dots {{
  position: absolute;
  left: 0;
  right: 0;
  bottom: 10px;
  display: flex;
  justify-content: center;
  gap: 6px;
  z-index: 3;
}}
.nc-dot {{
  width: 7px;
  height: 7px;
  border-radius: 999px;
  border: 0;
  background: rgba(255,255,255,0.42);
  padding: 0;
  cursor: pointer;
}}
.nc-dot.active {{
  width: 18px;
  background: #FFFFFF;
}}
.news-side-stack {{
  display: flex;
  flex-direction: column;
  gap: 10px;
}}
.news-region-sel {{
  background: var(--surface);
  color: var(--ink);
  border: 1px solid var(--border);
  border-radius: 999px;
  padding: 5px 10px;
  font-size: 12px;
  cursor: pointer;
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
  border-radius: 14px;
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
.newtab-wrap.has-wp .safari-section-title,
.newtab-wrap.has-wp .fav-label,
.newtab-wrap.has-wp .wordmark,
.newtab-wrap.has-wp .quiet-link {{
  color: #FFFFFF !important;
  text-shadow: 0 1px 6px rgba(0, 0, 0, 0.58);
  opacity: 0.96;
}}
.newtab-wrap.has-wp .quiet-footer {{
  position: relative;
  z-index: 2;
}}
.newtab-wrap.has-wp .seg-btn,
.newtab-wrap.has-wp .news-region-sel,
.newtab-wrap.has-wp .sf-seg,
.newtab-wrap.has-wp .customize-btn {{
  background: rgba(255, 255, 255, 0.94);
  color: #141821;
  border-color: rgba(255, 255, 255, 0.65);
  box-shadow: 0 2px 10px rgba(0, 0, 0, 0.16);
}}
html[data-theme="dark"] .newtab-wrap.has-wp .seg-btn,
html[data-theme="dark"] .newtab-wrap.has-wp .news-region-sel,
html[data-theme="dark"] .newtab-wrap.has-wp .sf-seg,
html[data-theme="dark"] .newtab-wrap.has-wp .customize-btn {{
  background: rgba(28, 30, 38, 0.92);
  color: #F5F5F7;
  border-color: rgba(255, 255, 255, 0.18);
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
  margin-bottom: 26px;
}}
.group-title {{
  font-size: 13px;
  font-weight: 600;
  color: var(--ink);
  margin: 0 0 10px;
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
  font-size: 12.5px;
  font-weight: 400;
  cursor: pointer;
  transition: border-color 110ms ease, background 110ms ease;
}}
.btn-ghost:hover {{
  border-color: var(--accent);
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
  border-radius: 9px;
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
  border-radius: 9px;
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
  background: transparent;
  color: var(--muted);
  border: 1px solid var(--border);
  border-radius: 999px;
  padding: 5px 12px;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: color 110ms ease, background 110ms ease, border-color 110ms ease;
}}
.seg-btn:hover {{
  color: var(--ink);
  border-color: var(--accent);
}}
.seg-btn.active {{
  background: var(--accent);
  color: var(--accent-on);
  border-color: var(--accent);
}}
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
  border-radius: 7px;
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
  gap: 12px;
  padding: 12px 14px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 12px;
  margin-bottom: 8px;
  transition: border-color 110ms ease;
}}
.dl-row:hover {{
  border-color: var(--accent);
}}
.dl-icon {{
  width: 36px;
  height: 36px;
  border-radius: 10px;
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
@media (prefers-reduced-motion: reduce) {{
  *, *::before, *::after {{
    transition-duration: 0.01ms !important;
    animation-duration: 0.01ms !important;
  }}
}}
</style>
</head>
<body>
{body_html}
<script>
(function() {{
  function post(msg) {{
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage(msg);
    }}
  }}
  window.vaneCmd = function(cmd) {{
    post("vane_cmd:" + cmd);
  }};
  document.addEventListener("click", function(ev) {{
    const navEl = ev.target.closest("[data-nav]");
    if (navEl) {{
      ev.preventDefault();
      post("vane_nav:" + navEl.getAttribute("data-nav"));
      return;
    }}
    const cmdEl = ev.target.closest("[data-cmd]");
    if (cmdEl) {{
      ev.preventDefault();
      post("vane_cmd:" + cmdEl.getAttribute("data-cmd"));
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
    const q = histFilter ? histFilter.value.trim().toLowerCase() : "";
    rows.forEach(function(row) {{
      const hay = row.getAttribute("data-hay") || "";
      const st = (row.getAttribute("data-status") || "").toLowerCase();
      const matchQ = !q || hay.indexOf(q) !== -1;
      const matchS = activeDlStatus === "all" || st === activeDlStatus;
      row.style.display = (matchQ && matchS) ? "" : "none";
      const tEl = row.querySelector(".dl-time");
      const ts = Number(row.getAttribute("data-ts") || 0);
      if (tEl && ts > 0 && !tEl.getAttribute("data-fmt")) {{
        const dt = new Date(ts * 1000);
        tEl.textContent = dt.toLocaleString(undefined, {{ month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" }});
        tEl.setAttribute("data-fmt", "1");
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
    ntInput.addEventListener("focus", function() {{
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
          cmd.innerHTML = '<div><div style="font-size:17px;font-weight:700;">' + String(data.answer.result).replace(/</g,"&lt;") + '</div><div style="font-size:11px;color:var(--nt-muted);">' + String(data.answer.subtitle || "").replace(/</g,"&lt;") + '</div></div><span style="font-size:11px;font-weight:600;color:var(--accent);">Copy</span>';
          cmd.addEventListener("click", function() {{
            if (navigator.clipboard) navigator.clipboard.writeText(String(data.answer.copy || data.answer.result)).catch(function(){{}});
            ntDrop.classList.remove("open");
          }});
          ntDrop.appendChild(cmd);
          count++;
        }}
        (data.items || []).forEach(function(item) {{
          const b = document.createElement("button");
          b.type = "button";
          b.className = "nt-sug-row";
          b.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + String(item.label || "").replace(/</g,"&lt;") + '</span><span class="nt-sug-sub">' + String(item.sub || "").replace(/</g,"&lt;") + '</span>';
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
    ntInput.addEventListener("focus", function() {{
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
          cmd.innerHTML = '<div><div style="font-size:17px;font-weight:700;">' + String(data.answer.result).replace(/</g,"&lt;") + '</div><div style="font-size:11px;color:var(--nt-muted);">' + String(data.answer.subtitle || "").replace(/</g,"&lt;") + '</div></div><span style="font-size:11px;font-weight:600;color:var(--accent);">Copy</span>';
          cmd.addEventListener("click", function() {{
            if (navigator.clipboard) navigator.clipboard.writeText(String(data.answer.copy || data.answer.result)).catch(function(){{}});
            ntDrop.classList.remove("open");
          }});
          ntDrop.appendChild(cmd);
          count++;
        }}
        (data.items || []).forEach(function(item) {{
          const b = document.createElement("button");
          b.type = "button";
          b.className = "nt-sug-row";
          b.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + String(item.label || "").replace(/</g,"&lt;") + '</span><span class="nt-sug-sub">' + String(item.sub || "").replace(/</g,"&lt;") + '</span>';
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
    ntInput.addEventListener("focus", function() {{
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
          cmd.innerHTML = '<div><div style="font-size:17px;font-weight:700;">' + String(data.answer.result).replace(/</g,"&lt;") + '</div><div style="font-size:11px;color:var(--nt-muted);">' + String(data.answer.subtitle || "").replace(/</g,"&lt;") + '</div></div><span style="font-size:11px;font-weight:600;color:var(--accent);">Copy</span>';
          cmd.addEventListener("click", function() {{
            if (navigator.clipboard) navigator.clipboard.writeText(String(data.answer.copy || data.answer.result)).catch(function(){{}});
            ntDrop.classList.remove("open");
          }});
          ntDrop.appendChild(cmd);
          count++;
        }}
        (data.items || []).forEach(function(item) {{
          const b = document.createElement("button");
          b.type = "button";
          b.className = "nt-sug-row";
          b.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + String(item.label || "").replace(/</g,"&lt;") + '</span><span class="nt-sug-sub">' + String(item.sub || "").replace(/</g,"&lt;") + '</span>';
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
  applyHistoryGrouping();
      }} else {{
        applyDownloadFilter();
      }}
    }});
  }}
  const custBtn = document.getElementById("customize-toggle");
  const custPop = document.getElementById("customize-popover");
  if (custBtn && custPop) {{
    custBtn.addEventListener("click", function(ev) {{
      ev.stopPropagation();
      custPop.classList.toggle("open");
    }});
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
      post("vane_cmd:news_category:" + cat);
      return;
    }}
  }});
  const regSel = document.getElementById("vane-news-region");
  if (regSel) {{
    regSel.addEventListener("change", function() {{
      post("vane_cmd:news_region:" + regSel.value);
    }});
  }}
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
  const carousel = document.getElementById("vane-news-carousel");
  if (carousel) {{
    const slides = Array.from(carousel.querySelectorAll(".nc-slide"));
    const dots = Array.from(carousel.querySelectorAll(".nc-dot"));
    let idx = 0;
    let paused = false;
    function showSlide(next) {{
      if (slides.length === 0) return;
      idx = (next + slides.length) % slides.length;
      slides.forEach(function(s, i) {{ s.classList.toggle("active", i === idx); }});
      dots.forEach(function(d, i) {{ d.classList.toggle("active", i === idx); }});
    }}
    const prevBtn = carousel.querySelector(".nc-arrow.prev");
    const nextBtn = carousel.querySelector(".nc-arrow.next");
    if (prevBtn) prevBtn.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(idx - 1); }});
    if (nextBtn) nextBtn.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(idx + 1); }});
    dots.forEach(function(d, i) {{
      d.addEventListener("click", function(e) {{ e.stopPropagation(); showSlide(i); }});
    }});
    carousel.addEventListener("mouseenter", function() {{ paused = true; }});
    carousel.addEventListener("mouseleave", function() {{ paused = false; }});
    if (slides.length > 1) {{
      setInterval(function() {{ if (!paused) showSlide(idx + 1); }}, 7000);
    }}
  }}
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
    ntInput.addEventListener("focus", function() {{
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
          cmd.innerHTML = '<div><div style="font-size:17px;font-weight:700;">' + String(data.answer.result).replace(/</g,"&lt;") + '</div><div style="font-size:11px;color:var(--nt-muted);">' + String(data.answer.subtitle || "").replace(/</g,"&lt;") + '</div></div><span style="font-size:11px;font-weight:600;color:var(--accent);">Copy</span>';
          cmd.addEventListener("click", function() {{
            if (navigator.clipboard) navigator.clipboard.writeText(String(data.answer.copy || data.answer.result)).catch(function(){{}});
            ntDrop.classList.remove("open");
          }});
          ntDrop.appendChild(cmd);
          count++;
        }}
        (data.items || []).forEach(function(item) {{
          const b = document.createElement("button");
          b.type = "button";
          b.className = "nt-sug-row";
          b.innerHTML = '<span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">' + String(item.label || "").replace(/</g,"&lt;") + '</span><span class="nt-sug-sub">' + String(item.sub || "").replace(/</g,"&lt;") + '</span>';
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
        ("History", "vane://history"),
        ("Downloads", "vane://downloads"),
        ("Extensions", "vane://extensions"),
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

fn build_newtab(data: &InternalPageData) -> (String, String) {
    let wrap_cls = if data.is_private {
        "newtab-wrap is-private"
    } else {
        "newtab-wrap"
    };
    let page_title = if data.is_private {
        "Private Tab"
    } else {
        "New Tab"
    };
    let heading_html = if data.is_private {
        r##"<div class="brand-stack">
      <svg width="42" height="42" viewBox="0 0 48 48" fill="none" aria-label="Private Browsing">
        <rect x="4" y="4" width="40" height="40" rx="12" fill="rgba(165,148,249,0.18)" stroke="rgba(165,148,249,0.45)" stroke-width="1.5"/>
        <path d="M12 24h24" stroke="#A594F9" stroke-width="2.4" stroke-linecap="round"/>
        <path d="M16 24l3-9.5a2 2 0 0 1 1.9-1.4h6.2a2 2 0 0 1 1.9 1.4L32 24" fill="#A594F9"/>
        <circle cx="18.5" cy="30.5" r="4.2" stroke="#F2F4F8" stroke-width="2"/>
        <circle cx="29.5" cy="30.5" r="4.2" stroke="#F2F4F8" stroke-width="2"/>
        <line x1="22.7" y1="30.5" x2="25.3" y2="30.5" stroke="#F2F4F8" stroke-width="2"/>
      </svg>
      <h1 class="wordmark">Private Browsing</h1>
    </div>
    <p class="private-hero-caption">Pages you visit in this tab are not saved to History, autofill is disabled, and cookies are cleared automatically when you close it.</p>"##
            .to_string()
    } else {
        // Apple Safari Desktop Start Page: serene open canvas with zero hero logo or wordmark.
        r#"<div style="height:26px;"></div>"#.to_string()
    };
    let placeholder = if data.is_private {
        "Search privately or enter website"
    } else {
        "Search or enter website"
    };

    let mut favs_html = String::new();
    if data.show_newtab_pins && !data.bookmarks.is_empty() {
        favs_html.push_str(r#"<section class="safari-section" aria-label="Favorites"><h2 class="safari-section-title">Favorites</h2><div class="fav-grid">"#);
        for (title, url) in data.bookmarks.iter().take(12) {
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
        "InPrivate Session Active"
    } else if data.ublock_active {
        "uBlock Origin Lite Active"
    } else if data.shield_enabled {
        "Vane Shield Active"
    } else {
        "Adblocker Paused"
    };
    let shield_desc = if data.is_private {
        format!(
            "No history saved · DNS: {}{}",
            html_escape(&data.dns_provider_label),
            if data.proxy_active { " · Proxy active" } else { "" }
        )
    } else if data.ublock_active {
        format!(
            "Blocking ads & trackers · DNS: {}{}",
            html_escape(&data.dns_provider_label),
            if data.proxy_active { " · Proxy active" } else { "" }
        )
    } else {
        format!(
            "{} trackers blocked · DNS: {}",
            data.blocked_total,
            html_escape(&data.dns_provider_label)
        )
    };
    let privacy_action = if data.is_private {
        r#"<button type="button" class="glass-pill" data-nav="vane://settings">Settings</button>"#
    } else {
        r#"<button type="button" class="glass-pill" data-cmd="new_private_tab">New Private</button>"#
    };
    let privacy_html = format!(
        r##"<section class="safari-section" aria-label="Privacy Report">
      <h2 class="safari-section-title">Privacy Report</h2>
      <div class="privacy-card">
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
          {privacy_action}
        </div>
      </div>
    </section>"##
    );

    let mut insights_html = String::new();
    if !data.is_private && data.news_feed_mode_id != "off" {
        let mode_off = if data.news_feed_mode_id == "off" { "active" } else { "" };
        let mode_part = if data.news_feed_mode_id == "partial" { "active" } else { "" };
        let mode_full = if data.news_feed_mode_id == "full" { "active" } else { "" };
        let mode_seg = format!(
            r#"<div class="sf-seg" role="group" aria-label="Media Insights display"><button type="button" class="{mode_off}" data-cmd="news_mode:off">Off</button><button type="button" class="{mode_part}" data-cmd="news_mode:partial">Partial</button><button type="button" class="{mode_full}" data-cmd="news_mode:full">Full</button></div>"#
        );

        let reg_opts: String = crate::news::NEWS_REGIONS
            .iter()
            .map(|(code, label)| {
                let sel = if data.news_region.eq_ignore_ascii_case(code) {
                    " selected"
                } else {
                    ""
                };
                format!(r#"<option value="{code}"{sel}>{label}</option>"#)
            })
            .collect();
        let region_select = format!(
            r#"<select id="vane-news-region" class="news-region-sel" aria-label="News region">{reg_opts}</select>"#
        );

        let body_cards = if data.news_items.is_empty() {
            r#"<div class="recent-list"><div class="recent-row" style="cursor:default;"><span class="recent-card-meta"><span class="recent-card-title" style="font-weight:500;color:var(--nt-muted);">Fetching curated stories for your region &amp; category — zero tracking.</span></span><button type="button" class="glass-pill" data-cmd="news_refresh">Refresh</button></div></div>"#.to_string()
        } else if data.news_feed_mode_id == "partial" {
            let mut rows = String::from(r#"<div class="recent-list">"#);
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
            let mut cat_bar = String::from(r#"<div class="controls-row" style="margin-bottom:12px;">"#);
            for (cid, clabel) in crate::news::NEWS_CATEGORIES {
                let active_cls = if data.news_category.eq_ignore_ascii_case(cid) {
                    "seg-btn active"
                } else {
                    "seg-btn"
                };
                cat_bar.push_str(&format!(
                    r#"<button type="button" class="{active_cls}" data-news-cat="{cid}">{clabel}</button>"#
                ));
            }
            cat_bar.push_str(&format!(
                r#"{region_select}<button type="button" class="seg-btn" data-cmd="news_refresh">Refresh</button></div>"#
            ));

            // Featured interactive photo carousel (top 5 stories)
            let hero_count = data.news_items.len().min(5);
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
                    r#"<button type="button" class="nc-slide{act}" data-nav="{}">{img}<div class="nc-scrim"><span class="nc-badge">{}</span><p class="nc-title">{}</p><span class="nc-meta">{meta}</span></div></button>"#,
                    html_escape(url),
                    html_escape(category),
                    html_escape(title)
                ));
                dots_html.push_str(&format!(
                    r#"<button type="button" class="nc-dot{act}" aria-label="Story {}"></button>"#,
                    i + 1
                ));
            }
            let carousel_html = format!(
                r#"<div id="vane-news-carousel" class="news-carousel">{slides_html}<button type="button" class="nc-arrow prev" aria-label="Previous story">&#8249;</button><button type="button" class="nc-arrow next" aria-label="Next story">&#8250;</button><div class="nc-dots">{dots_html}</div></div>"#
            );

            // Side highlight stack (2 compact photo cards beside carousel)
            let mut side_html = String::from(r#"<div class="news-side-stack">"#);
            for (title, url, source, category, published, image_url) in
                data.news_items.iter().skip(hero_count).take(2)
            {
                let dt = if published.is_empty() {
                    html_escape(source)
                } else {
                    format!("{} · {}", html_escape(source), html_escape(published))
                };
                let hero = if !image_url.trim().is_empty() {
                    format!(
                        r#"<img class="news-hero" style="height:82px;" src="{}" alt="" loading="lazy" onerror="this.style.display='none';">"#,
                        html_escape(image_url)
                    )
                } else {
                    String::new()
                };
                side_html.push_str(&format!(
                    r#"<button type="button" class="news-card" data-nav="{}"><div>{hero}<p class="news-title" style="font-size:13px;">{}</p></div><div class="news-meta"><span class="news-cat">{}</span><span>{dt}</span></div></button>"#,
                    html_escape(url),
                    html_escape(title),
                    html_escape(category),
                ));
            }
            side_html.push_str("</div>");

            let mut grid = format!(r#"{cat_bar}<div class="news-mag-top">{carousel_html}{side_html}</div><div class="news-grid">"#);
            for (title, url, source, category, published, image_url) in
                data.news_items.iter().skip(hero_count + 2).take(10)
            {
                let dt = if published.is_empty() {
                    html_escape(source)
                } else {
                    format!("{} · {}", html_escape(source), html_escape(published))
                };
                let hero = if !image_url.trim().is_empty() {
                    format!(
                        r#"<img class="news-hero" src="{}" alt="" loading="lazy" onerror="this.style.display='none';">"#,
                        html_escape(image_url)
                    )
                } else {
                    String::new()
                };
                grid.push_str(&format!(
                    r#"<button type="button" class="news-card" data-nav="{}"><div>{hero}<p class="news-title">{}</p></div><div class="news-meta"><span class="news-cat">{}</span><span>{dt}</span></div></button>"#,
                    html_escape(url),
                    html_escape(title),
                    html_escape(category),
                ));
            }
            grid.push_str("</div>");
            grid
        };

        insights_html = format!(
            r#"<section class="newtab-wide safari-section" aria-label="Media Insights" style="max-width:min(1360px,94vw);">
      <div class="section-head-row">
        <h2 class="safari-section-title" style="margin:0;">Media Insights</h2>
        {mode_seg}
      </div>
      {body_cards}
    </section>"#
        );
    }

    let mut recent_html = String::new();
    if !data.is_private && data.show_newtab_recent && !data.history.is_empty() {
        recent_html.push_str(r#"<section class="safari-section" aria-label="Recently Visited"><h2 class="safari-section-title">Recently Visited</h2><div class="recent-list">"#);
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
    let wrap_extra_cls = if has_wp { format!("{wrap_cls} has-wp") } else { wrap_cls.to_string() };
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
        let wp_id = data.newtab_wallpaper_id.as_str();
        let wp_act = |id: &str| if wp_id == id { " active" } else { "" };
        let auto_off = if data.wallpaper_auto_switch == "off" { "active" } else { "" };
        let auto_tab = if data.wallpaper_auto_switch == "every_tab" { "active" } else { "" };
        let auto_day = if data.wallpaper_auto_switch == "daily" { "active" } else { "" };
        let mut photo_grid = String::from(
            r#"<button type="button" class="wp-chip light-txt" style="height:46px;background:#F5F5F7;border-color:#CBD5E1;" data-cmd="wallpaper:none">None</button>"#,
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
            r##"<button type="button" id="customize-toggle" class="customize-btn" aria-label="Customize Start Page">
  <svg width="13" height="13" viewBox="0 0 24 24" fill="none"><path d="M4 7h16M4 12h16M4 17h16" stroke="currentColor" stroke-width="2" stroke-linecap="round"/><circle cx="9" cy="7" r="2.2" fill="currentColor"/><circle cx="15" cy="12" r="2.2" fill="currentColor"/><circle cx="11" cy="17" r="2.2" fill="currentColor"/></svg>
  Customize
</button>
<div id="customize-popover" class="customize-pop" role="dialog" aria-label="Customize Start Page">
  <div class="cust-row"><span>Favorites</span><button type="button" class="btn-ghost" data-cmd="newtab_pins_toggle">{pin_btn}</button></div>
  <div class="cust-row"><span>Recently Visited</span><button type="button" class="btn-ghost" data-cmd="newtab_recent_toggle">{rec_btn}</button></div>
  <div class="cust-row" style="flex-direction:column;align-items:flex-start;gap:6px;">
    <span>Media Insights</span>
    <div class="sf-seg">
      <button type="button" class="{mo}" data-cmd="news_mode:off">Off</button>
      <button type="button" class="{mp}" data-cmd="news_mode:partial">Partial</button>
      <button type="button" class="{mf}" data-cmd="news_mode:full">Full</button>
    </div>
  </div>
  <div class="cust-row" style="flex-direction:column;align-items:flex-start;gap:6px;">
    <span>Wallpaper Photos</span>
    <div class="wp-grid">{photo_grid}</div>
    <span style="font-size:11px;color:var(--muted);margin-top:2px;">Auto-switch wallpaper</span>
    <div class="sf-seg">
      <button type="button" class="{auto_off}" data-cmd="wallpaper_auto:off">Off</button>
      <button type="button" class="{auto_tab}" data-cmd="wallpaper_auto:every_tab">Every Tab</button>
      <button type="button" class="{auto_day}" data-cmd="wallpaper_auto:daily">Daily</button>
    </div>
    <div class="controls-row" style="width:100%;margin-top:2px;">
      <button type="button" class="btn-ghost" style="flex:1;" data-cmd="wallpaper_refresh">New Photos</button>
      <button type="button" class="btn-ghost" style="flex:1;" data-cmd="wallpaper_pick">Upload...</button>
    </div>
    <div style="display:none;">{}</div>
  </div>
</div>"##,
            wp_act(""),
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
        <input id="vane-search-input" class="search-input" type="text" placeholder="{placeholder}" aria-label="{placeholder}" autofocus>
        <button type="submit" class="safari-go" aria-label="Search">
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
    {insights_html}
  </div>
  <div class="newtab-inner" style="padding-top:0;">
    {recent_html}
  </div>
  <footer class="quiet-footer">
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
            r#"<div class="empty">No downloads yet. Files you save in Vane appear here with size, path, and quick open actions.</div>"#,
        );
    } else {
        for (id, filename, url, path, status, ts, size_bytes) in &data.downloads {
            let badge_cls = match status.as_str() {
                "Completed" => "badge on",
                "Failed" => "badge err",
                _ => "badge off",
            };
            let st_key = match status.as_str() {
                "Completed" => "completed",
                "Failed" => "failed",
                _ => "inprogress",
            };
            let hay = html_escape(&format!(
                "{} {} {}",
                filename.to_lowercase(),
                url.to_lowercase(),
                path.to_lowercase()
            ));
            let size_str = format_size_label(*size_bytes);
            let mut meta_parts = vec![html_escape(&host_label(url))];
            if !size_str.is_empty() {
                meta_parts.push(html_escape(&size_str));
            }
            let sub_meta = meta_parts.join(" &middot; ");
            let open_btn = if status == "Completed" && !path.is_empty() {
                format!(r#"<button type="button" class="btn-ghost" data-cmd="dl_open:{id}">Open</button>"#)
            } else {
                String::new()
            };
            let reveal_btn = if !path.is_empty() {
                format!(r#"<button type="button" class="btn-ghost" data-cmd="dl_reveal:{id}">Show in Folder</button>"#)
            } else {
                String::new()
            };
            rows_html.push_str(&format!(
                r##"<div class="dl-row" data-dl-row="1" data-status="{st_key}" data-ts="{ts}" data-hay="{hay}">
  <span class="dl-icon">{}</span>
  <div class="dl-meta">
    <p class="h-title">{}</p>
    <p class="h-sub">{sub_meta} &middot; <span class="dl-time"></span></p>
  </div>
  <span class="{badge_cls}">{}</span>
  <div class="dl-actions">
    {open_btn}
    {reveal_btn}
    <button type="button" class="icon-act danger" data-cmd="dl_remove:{id}" title="Remove from list" aria-label="Remove download">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none"><path d="M6 6l12 12M18 6L6 18" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>
    </button>
  </div>
</div>"##,
                file_type_svg(filename),
                html_escape(filename),
                html_escape(status)
            ));
        }
    }

    let clear_btn = if data.downloads.is_empty() {
        String::new()
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="clear_downloads">Clear List</button>"#
            .to_string()
    };
    let folder_note = if data.download_dir.is_empty() {
        "System Downloads folder"
    } else {
        data.download_dir.as_str()
    };

    let ask_btn = if data.ask_download_location {
        r#"<button type="button" class="btn-ghost active" data-cmd="ask_dl_toggle">Ask Where to Save: On</button>"#
    } else {
        r#"<button type="button" class="btn-ghost" data-cmd="ask_dl_toggle">Ask Where to Save: Off</button>"#
    };

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Downloads</h1>
        <p class="page-sub">{} item(s) &middot; Saving to {}</p>
      </div>
    </div>
    <div class="controls-row">
      {ask_btn}
      <button type="button" class="btn-ghost" data-cmd="dl_open_folder">Open in Explorer</button>
      {clear_btn}
    </div>
  </div>
  {}
  <div class="inline-form" style="margin-bottom:12px;">
    <input id="history-filter" class="text-input" type="search" placeholder="Search downloads by filename or site..." aria-label="Search downloads">
  </div>
  <div class="seg-row" role="tablist" aria-label="Filter by status">
    <button type="button" class="seg-btn active" data-dl-filter="all">All</button>
    <button type="button" class="seg-btn" data-dl-filter="completed">Completed</button>
    <button type="button" class="seg-btn" data-dl-filter="inprogress">Downloading</button>
    <button type="button" class="seg-btn" data-dl-filter="failed">Failed</button>
  </div>
  {rows_html}
</main>"#,
        vane_logo_svg(34),
        data.downloads.len(),
        html_escape(folder_note),
        page_nav("vane://downloads")
    );
    ("Downloads".to_string(), page_shell("Downloads", data, &body))
}

fn build_extensions(data: &InternalPageData) -> (String, String) {
    let mut rows_html = String::new();
    if data.extensions.is_empty() {
        rows_html.push_str(
            r#"<div class="empty">No extensions installed yet. Install directly from the Chrome Web Store below or drop an unpacked folder into extensions/.</div>"#,
        );
    } else {
        for (id, name, ver, enabled, patterns) in &data.extensions {
            let toggle_label = if *enabled { "Disable" } else { "Enable" };
            let badge = if *enabled {
                r#"<span class="badge on">Enabled</span>"#
            } else {
                r#"<span class="badge off">Disabled</span>"#
            };
            let is_ubol = name.to_ascii_lowercase().contains("ublock")
                || id.to_ascii_lowercase().contains("ublock");
            let upd_btn = if is_ubol {
                r#"<button type="button" class="btn-ghost" data-cmd="adblock_install_update">Update from Store</button>"#
            } else {
                ""
            };
            let pat_text = if patterns.is_empty() {
                "Chrome MV3/MV2 extension".to_string()
            } else {
                format!("Matches: {}", html_escape(patterns))
            };
            rows_html.push_str(&format!(
                r#"<div class="row"><div><p class="row-title">{}</p><p class="row-sub">{} · {}</p></div><div class="controls-row">{badge}{upd_btn}<button type="button" class="btn-ghost" data-cmd="ext_toggle:{}">{toggle_label}</button></div></div>"#,
                html_escape(name),
                html_escape(ver),
                pat_text,
                html_escape(id)
            ));
        }
    }

    let mut catalog_html = String::from(r#"<div class="cws-grid">"#);
    for feat in crate::cws::CWS_FEATURED_EXTENSIONS {
        let installed = data.extensions.iter().any(|(id, name, _, _, _)| {
            id.eq_ignore_ascii_case(feat.folder_name)
                || id.eq_ignore_ascii_case(feat.id)
                || name.eq_ignore_ascii_case(feat.name)
        });
        let official_badge = if feat.is_official {
            r#"<span class="badge on">Official</span>"#
        } else {
            r#"<span class="badge">Store</span>"#
        };
        let btn_lbl = if installed { "Update" } else { "Install" };
        catalog_html.push_str(&format!(
            r#"<div class="cws-card"><div><div style="display:flex;justify-content:space-between;align-items:center;gap:8px;margin-bottom:6px;"><strong style="font-size:13.5px;">{}</strong>{official_badge}</div><p class="row-sub" style="margin:0;">{}</p></div><div style="display:flex;justify-content:space-between;align-items:center;gap:8px;"><span style="font-size:11px;color:var(--muted);">{}</span><button type="button" class="btn-primary" data-cmd="cws_install:{}">{btn_lbl}</button></div></div>"#,
            html_escape(feat.name),
            html_escape(feat.summary),
            html_escape(feat.category),
            feat.id
        ));
    }
    catalog_html.push_str("</div>");

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Extensions</h1>
        <p class="page-sub">Chrome Web Store catalog &amp; unpacked MV3 extensions</p>
      </div>
    </div>
    <div class="controls-row">
      <button type="button" class="btn-ghost" data-cmd="open_url:https://chromewebstore.google.com/">Browse Web Store</button>
      <button type="button" class="btn-ghost" data-cmd="ext_rescan">Rescan</button>
    </div>
  </div>
  {}
  <section class="group">
    <h2 class="group-title">Install Any Chrome Web Store Extension</h2>
    <div class="sf-card" style="padding:14px 16px;">
      <p class="row-sub" style="margin:0 0 10px;">Paste a Chrome Web Store URL or 32-character extension ID to download, unpack, and enable it directly inside Vane.</p>
      <form id="vane-cws-form" class="inline-form">
        <input id="vane-cws-input" class="text-input" type="text" placeholder="https://chromewebstore.google.com/detail/... or extension ID" aria-label="Chrome Web Store URL or ID">
        <button type="submit" class="btn-primary">Install</button>
      </form>
    </div>
  </section>
  <section class="group">
    <h2 class="group-title">Installed Extensions</h2>
    {rows_html}
  </section>
  <section class="group">
    <h2 class="group-title">Popular Chrome Web Store Catalog</h2>
    {catalog_html}
  </section>
</main>"#,
        vane_logo_svg(34),
        page_nav("vane://extensions")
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

    let wv2_cls = if data.engine_backend_id != "cef" { "btn-ghost active" } else { "btn-ghost" };
    let cef_cls = if data.engine_backend_id == "cef" { "btn-ghost active" } else { "btn-ghost" };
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
        ("Spatial 3D", "dolby_cinema"),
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

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">Settings</h1>
        <p class="page-sub">Vane 1.2 on vEngine (Chromium {})</p>
      </div>
    </div>
  </div>
  {}
  <section class="group">
    <h2 class="group-title">General, Start Page &amp; vEngine</h2>
    <div class="sf-card">
      <div class="sf-row" style="flex-direction: column; align-items: flex-start; gap: 10px;">
        <div><p class="row-title">vEngine Backend</p><p class="row-sub">{}</p></div>
        <div class="controls-row">
          <button type="button" class="{wv2_cls}" data-cmd="engine_backend:webview2">Integrated Chromium</button>
          <button type="button" class="{cef_cls}" data-cmd="engine_backend:cef">Standalone Chromium (CEF)</button>
          <button type="button" class="btn-ghost" data-cmd="open_cef_dir">Open CEF Folder</button>
        </div>
      </div>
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
    <h2 class="group-title">Appearance</h2>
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
          <input id="vane-custom-color" type="color" value="{}" style="width:40px;height:30px;border:1px solid var(--border);border-radius:7px;background:transparent;cursor:pointer;" aria-label="Custom browser color">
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
    <h2 class="group-title">Privacy &amp; Ad Blocker</h2>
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
        <div><p class="row-title">Block third-party cookies</p><p class="row-sub">Applies to new Chromium contexts (restart Vane to apply)</p></div>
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
        <div><p class="row-title">Browsing data</p><p class="row-sub">Clear history, download list, or Chromium cache and cookies</p></div>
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
    <h2 class="group-title">Downloads</h2>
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
    <h2 class="group-title">Media &amp; Entertainment Audio</h2>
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
    <h2 class="group-title">Tabs &amp; Performance</h2>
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
</main>"#,
        vane_logo_svg(34),
        html_escape(&data.webview2_version),
        page_nav("vane://settings"),
        html_escape(&data.engine_status_summary),
        html_escape(color_val),
        html_escape(&data.adblock_update_status),
        data.private_tab_count,
        html_escape(if data.download_dir.is_empty() { "System Downloads folder" } else { &data.download_dir }),
        data.zoom_pct,
        data.tab_count,
        data.suspended_count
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
        for (_id, name, ver, enabled, _pats) in &data.extensions {
            let b = if *enabled {
                r#"<span class="badge on">Active</span>"#
            } else {
                r#"<span class="badge off">Disabled</span>"#
            };
            ext_rows.push_str(&format!(
                r#"<div class="row"><div><p class="row-title">{}</p><p class="row-sub">Chromium extension · {}</p></div>{b}</div>"#,
                html_escape(name),
                html_escape(ver)
            ));
        }
    }

    let libs = [
        ("vane-app", "1.2.0", "Desktop shell, windowing, UI chrome, shortcuts, state orchestration"),
        ("vane-engine", "1.2.0", "Dual-backend vEngine, CWS CRX3 installer, screen capture, audio DSP, news & FX workers"),
        ("vane-core", "1.2.0", "Vane Command evaluator, tab groups, atomic state store, URL normalization, MV3 manifest parser"),
        ("wry", "0.58.2", "Cross-platform Chromium embedding layer"),
        ("eframe / egui / egui_glow", "0.31.1", "Immediate-mode GPU UI renderer (OpenGL)"),
        ("winit / glutin", "0.30.13 / 0.32.3", "Native OS event loop and WGL context management"),
        ("windows-sys", "0.59.0", "Direct Win32 DWM, Shell AppUserModelID, Save-As dialogs, ToolHelp, WinHTTP"),
        ("serde / serde_json", "1.0.230 / 1.0.157", "Atomic JSON session and config persistence"),
        ("url", "2.5.9", "WHATWG URL parsing and normalization"),
        ("image", "0.25.10", "PNG decoding/encoding for favicons and embedded Windows .ico assets"),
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
        r#"<div class="row"><div style="min-width:0;"><p class="row-title">vEngine Chromium Runtime</p><p class="row-sub">Blink, V8, Skia, BoringSSL, QUIC/HTTP3, Widevine/PlayReady DRM</p></div><span class="badge on" style="font-variant-numeric:tabular-nums;">{}</span></div>"#,
        html_escape(&data.webview2_version)
    ));

    let body = format!(
        r#"<main class="page-wrap">
  <div class="page-head">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title">vEngine Runtime Inspector</h1>
        <p class="page-sub">{}</p>
      </div>
    </div>
    <div class="controls-row">
      <button type="button" class="btn-ghost" data-cmd="sleep_idle">Sleep Idle Tabs</button>
      <button type="button" class="btn-primary" data-cmd="refresh_inspector">Refresh</button>
    </div>
  </div>
  {}
  <section class="group">
    <h2 class="group-title">Process and Memory Telemetry</h2>
    <div class="row">
      <div><p class="row-title">Vane Desktop Shell (Rust)</p><p class="row-sub">PID {} · AppUserModelID: Vane.Browser.Desktop</p></div>
      <span class="badge" style="font-variant-numeric:tabular-nums;">{:.1} MB</span>
    </div>
    <div class="row">
      <div><p class="row-title">Chromium Sandboxed Helpers and Renderers</p><p class="row-sub">{} child process(es) · GPU, Network, Storage, Per-Site Renderers</p></div>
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
    <div class="row"><div><p class="row-title">Rust Native Micro-Shell</p><p class="row-sub">Zero Electron/JS overhead in browser chrome; atomic crash-safe state persistence</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Strict Site Isolation</p><p class="row-sub">--site-per-process keeps cross-origin documents in separate sandboxed Chromium renderers</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Contextual Universal Launcher (Ctrl+Space)</p><p class="row-sub">Automatically scopes search to active site (YouTube, GitHub, Reddit) or universal Google</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Tab-Bound Split View &amp; Tab Groups</p><p class="row-sub">Split pairs stay attached to their tabs while new tabs open full-width cleanly</p></div><span class="badge on">Active</span></div>
    <div class="row"><div><p class="row-title">Media Pipe &amp; Force-Enabled PiP (Alt+P)</p><p class="row-sub">Sidebar seekable media control and Picture-in-Picture even when pages suppress it</p></div><span class="badge on">Active</span></div>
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
        html_escape(&data.engine_status_summary),
        page_nav("vane://inspector"),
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
        data.blocked_total
    );
    (
        "Runtime Inspector".to_string(),
        page_shell("Runtime Inspector", data, &body),
    )
}

fn build_pdf_studio(data: &InternalPageData) -> (String, String) {
    let body = format!(
        r##"<main class="page-wrap" style="max-width:1320px;padding:16px 20px 28px;">
  <div class="page-head" style="margin-bottom:12px;">
    <div class="page-brand">
      {}
      <div>
        <h1 class="page-title" style="font-size:21px;">Vane PDF Studio</h1>
        <p class="page-sub">Read, annotate, sign, redact &amp; export real PDF documents locally</p>
      </div>
    </div>
    <div class="controls-row">
      <button type="button" class="btn-primary" id="pdf-open-btn" data-cmd="pdf_open_dialog">Open PDF...</button>
      <button type="button" class="btn-ghost" id="pdf-export-btn">Export PDF</button>
      <button type="button" class="btn-ghost" onclick="window.print()">Print</button>
      <button type="button" class="btn-ghost" data-nav="vane://newtab">Home</button>
    </div>
  </div>
  <div class="sf-card" style="padding:10px 12px;margin-bottom:12px;display:flex;flex-wrap:wrap;gap:6px;align-items:center;">
    <button type="button" class="seg-btn active" data-pdf-tool="select">Select</button>
    <button type="button" class="seg-btn" data-pdf-tool="pen">Pen</button>
    <button type="button" class="seg-btn" data-pdf-tool="highlight">Highlight</button>
    <button type="button" class="seg-btn" data-pdf-tool="rect">Rectangle</button>
    <button type="button" class="seg-btn" data-pdf-tool="arrow">Arrow</button>
    <button type="button" class="seg-btn" data-pdf-tool="text">Text</button>
    <button type="button" class="seg-btn" data-pdf-tool="redact">Redact</button>
    <button type="button" class="seg-btn" id="pdf-sign-btn">Signature</button>
    <input type="color" id="pdf-color" value="#2563EB" title="Stroke color" style="width:28px;height:26px;border:1px solid var(--border);border-radius:6px;cursor:pointer;background:transparent;">
    <input type="range" id="pdf-size" min="1" max="24" value="3" title="Stroke width" style="width:76px;">
    <button type="button" class="seg-btn" id="pdf-rotate-btn">Rotate</button>
    <button type="button" class="seg-btn" id="pdf-dark-btn">Dark Read</button>
    <button type="button" class="seg-btn" id="pdf-undo-btn">Undo</button>
    <button type="button" class="seg-btn" id="pdf-clear-btn">Clear</button>
    <span id="pdf-status" style="margin-left:auto;font-size:11.5px;color:var(--muted);">Ready — blank canvas or open any PDF</span>
  </div>
  <div id="pdf-stage-wrap" style="position:relative;display:flex;justify-content:center;background:var(--surface);border:1px solid var(--border);border-radius:14px;padding:18px;min-height:680px;overflow:auto;">
    <div id="pdf-sheet" style="position:relative;width:820px;min-height:1060px;background:#FFFFFF;border-radius:6px;box-shadow:0 12px 36px rgba(0,0,0,0.14);overflow:hidden;transform-origin:top center;">
      <embed id="pdf-embed" type="application/pdf" style="position:absolute;inset:0;width:100%;height:100%;border:0;display:none;">
      <canvas id="pdf-canvas" width="820" height="1060" style="position:relative;z-index:2;display:block;width:100%;height:100%;cursor:crosshair;"></canvas>
    </div>
  </div>
</main>
<script>
(function(){{
  const canvas = document.getElementById("pdf-canvas");
  const ctx = canvas.getContext("2d");
  const embed = document.getElementById("pdf-embed");
  const sheet = document.getElementById("pdf-sheet");
  const statusEl = document.getElementById("pdf-status");
  let tool = "select";
  let drawing = false;
  let startX = 0, startY = 0;
  let ops = [];
  let currentFile = "vane-annotated.pdf";
  let rot = 0, darkRead = false;

  function redraw() {{
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ops.forEach(function(op) {{
      ctx.save();
      ctx.strokeStyle = op.color;
      ctx.fillStyle = op.color;
      ctx.lineWidth = op.size;
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      if (op.tool === "highlight") {{ ctx.globalAlpha = 0.28; ctx.lineWidth = op.size * 5; }}
      if (op.tool === "pen" || op.tool === "highlight") {{
        ctx.beginPath();
        op.pts.forEach(function(p, i) {{ if (i===0) ctx.moveTo(p.x, p.y); else ctx.lineTo(p.x, p.y); }});
        ctx.stroke();
      }} else if (op.tool === "rect") {{
        ctx.strokeRect(op.x, op.y, op.w, op.h);
      }} else if (op.tool === "redact") {{
        ctx.fillStyle = "#0B0D12";
        ctx.fillRect(op.x, op.y, op.w, op.h);
      }} else if (op.tool === "arrow") {{
        ctx.beginPath(); ctx.moveTo(op.x, op.y); ctx.lineTo(op.x2, op.y2); ctx.stroke();
        const a = Math.atan2(op.y2 - op.y, op.x2 - op.x);
        ctx.beginPath();
        ctx.moveTo(op.x2, op.y2);
        ctx.lineTo(op.x2 - 12 * Math.cos(a - 0.45), op.y2 - 12 * Math.sin(a - 0.45));
        ctx.moveTo(op.x2, op.y2);
        ctx.lineTo(op.x2 - 12 * Math.cos(a + 0.45), op.y2 - 12 * Math.sin(a + 0.45));
        ctx.stroke();
      }} else if (op.tool === "text") {{
        ctx.font = "600 " + (14 + op.size) + "px -apple-system, Segoe UI, sans-serif";
        ctx.fillText(op.text, op.x, op.y);
      }}
      ctx.restore();
    }});
  }}
  function pt(ev) {{
    const r = canvas.getBoundingClientRect();
    return {{ x: (ev.clientX - r.left) * (canvas.width / r.width), y: (ev.clientY - r.top) * (canvas.height / r.height) }};
  }}
  document.querySelectorAll("[data-pdf-tool]").forEach(function(b) {{
    b.addEventListener("click", function() {{
      tool = b.getAttribute("data-pdf-tool");
      document.querySelectorAll("[data-pdf-tool]").forEach(function(x) {{ x.classList.toggle("active", x === b); }});
      canvas.style.pointerEvents = (tool === "select" && embed.style.display !== "none") ? "none" : "auto";
    }});
  }});
  canvas.addEventListener("pointerdown", function(ev) {{
    if (tool === "select") return;
    const p = pt(ev);
    const color = document.getElementById("pdf-color").value;
    const size = Number(document.getElementById("pdf-size").value) || 3;
    if (tool === "text") {{
      const txt = prompt("Enter annotation text:");
      if (txt) {{ ops.push({{ tool: "text", x: p.x, y: p.y, text: txt, color, size }}); redraw(); }}
      return;
    }}
    drawing = true; startX = p.x; startY = p.y;
    if (tool === "pen" || tool === "highlight") ops.push({{ tool, color, size, pts: [p] }});
    else ops.push({{ tool, color, size, x: p.x, y: p.y, x2: p.x, y2: p.y, w: 0, h: 0 }});
  }});
  canvas.addEventListener("pointermove", function(ev) {{
    if (!drawing) return;
    const p = pt(ev);
    const cur = ops[ops.length - 1];
    if (cur.tool === "pen" || cur.tool === "highlight") cur.pts.push(p);
    else if (cur.tool === "arrow") {{ cur.x2 = p.x; cur.y2 = p.y; }}
    else {{ cur.w = p.x - startX; cur.h = p.y - startY; }}
    redraw();
  }});
  window.addEventListener("pointerup", function() {{ drawing = false; }});
  document.getElementById("pdf-undo-btn").addEventListener("click", function() {{ ops.pop(); redraw(); }});
  document.getElementById("pdf-clear-btn").addEventListener("click", function() {{ ops = []; redraw(); }});
  document.getElementById("pdf-rotate-btn").addEventListener("click", function() {{ rot = (rot + 90) % 360; sheet.style.transform = "rotate(" + rot + "deg)"; }});
  document.getElementById("pdf-dark-btn").addEventListener("click", function() {{ darkRead = !darkRead; sheet.style.filter = darkRead ? "invert(0.9) hue-rotate(180deg)" : ""; }});
  document.getElementById("pdf-sign-btn").addEventListener("click", function() {{
    tool = "pen";
    document.getElementById("pdf-color").value = "#111827";
    document.getElementById("pdf-size").value = "3";
    canvas.style.pointerEvents = "auto";
    statusEl.textContent = "Signature mode: draw your signature directly on the page.";
  }});
  document.getElementById("pdf-export-btn").addEventListener("click", function() {{
    // Render annotations over clean white page into a valid single-page PDF 1.4 JPEG stream
    const tmp = document.createElement("canvas");
    tmp.width = canvas.width; tmp.height = canvas.height;
    const tctx = tmp.getContext("2d");
    tctx.fillStyle = "#FFFFFF"; tctx.fillRect(0, 0, tmp.width, tmp.height);
    tctx.drawImage(canvas, 0, 0);
    const jpegUrl = tmp.toDataURL("image/jpeg", 0.92);
    const bin = atob(jpegUrl.split(",")[1]);
    const w = 612, h = 792;
    const objs = [
      "1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n",
      "2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj\n",
      "3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 " + w + " " + h + "] /Resources << /XObject << /Im0 4 0 R >> >> /Contents 5 0 R >> endobj\n",
      "4 0 obj << /Type /XObject /Subtype /Image /Width " + tmp.width + " /Height " + tmp.height + " /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length " + bin.length + " >> stream\n" + bin + "\nendstream endobj\n",
      "5 0 obj << /Length 44 >> stream\nq " + w + " 0 0 " + h + " 0 0 cm /Im0 Do Q\nendstream endobj\n"
    ];
    let pdf = "%PDF-1.4\n";
    const offs = [0];
    objs.forEach(function(o) {{ offs.push(pdf.length); pdf += o; }});
    const xref = pdf.length;
    pdf += "xref\n0 " + (objs.length + 1) + "\n0000000000 65535 f \n";
    for (let i = 1; i <= objs.length; i++) pdf += String(offs[i]).padStart(10, "0") + " 00000 n \n";
    pdf += "trailer << /Size " + (objs.length + 1) + " /Root 1 0 R >>\nstartxref\n" + xref + "\n%%EOF";
    const outB64 = btoa(pdf);
    if (window.ipc && window.ipc.postMessage) {{
      window.ipc.postMessage("vane_save_pdf:" + currentFile + "|" + outB64);
      statusEl.textContent = "Exported " + currentFile;
    }}
  }});
  window.__vaneLoadPdf = function(name, b64) {{
    currentFile = name || "document.pdf";
    embed.src = "data:application/pdf;base64," + b64 + "#toolbar=1";
    embed.style.display = "block";
    canvas.style.pointerEvents = (tool === "select") ? "none" : "auto";
    statusEl.textContent = "Loaded: " + currentFile + " — choose Pen / Highlight / Redact to annotate.";
  }};
}})();
</script>"##,
        vane_logo_svg(32)
    );
    ("Vane PDF Studio".to_string(), page_shell("Vane PDF Studio", data, &body))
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

pub fn build_internal_page_html(url: &str, data: &InternalPageData) -> (String, String) {
    match url.trim().to_ascii_lowercase().as_str() {
        "vane://extensions" => build_extensions(data),
        "vane://history" => build_history(data),
        "vane://downloads" => build_downloads(data),
        "vane://inspector" => build_inspector(data),
        "vane://settings" => build_settings(data),
        "vane://pdf" => build_pdf_studio(data),
        "vane://vault" => build_vault_page(data),
        _ => build_newtab(data),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_data() -> InternalPageData {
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
            extensions: vec![(
                "vane-badge".to_string(),
                "Vane Badge".to_string(),
                "MV3 v1.0.0".to_string(),
                true,
                "https://example.com/*".to_string(),
            )],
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
            main_pid: 1234,
            main_ram_mb: 42.5,
            child_process_count: 4,
            child_ram_mb: 180.0,
            engine_backend_id: "webview2".to_string(),
            engine_status_summary: "WebView2 Chromium (159.0.0.1) active".to_string(),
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
            audio_spatial_mode_id: "dolby_cinema".to_string(),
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

        let (t_insp, html_insp) = build_internal_page_html("vane://inspector", &data);
        assert_eq!(t_insp, "Runtime Inspector");
        assert!(html_insp.contains("vEngine Runtime Inspector"));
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
        assert!(html_dl.contains("dl_open:1"));
        assert!(html_dl.contains("dl_reveal:1"));
        assert!(html_dl.contains("dl_open_folder"));

        let (t_set, html_set) = build_internal_page_html("vane://settings", &data);
        assert_eq!(t_set, "Settings");
        assert!(html_set.contains("159.0.0.1"));
        assert!(html_set.contains("search_engine:duckduckgo"));
        assert!(html_set.contains("accent:blossom"));
        assert!(html_set.contains("shield_toggle"));
    }
}
