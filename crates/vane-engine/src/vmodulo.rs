//! `vModulo` — Modular Execution Architecture for `VaneOS` -> `vEngine`.
//!
//! Every browser capability executes as an isolated, named `vModulo` unit so
//! rendering (`vRenderM`), adaptive UI (`vElements`), media, acoustics, motion
//! physics, networking, shielding, vault security, extensions, and workspace
//! state stay decoupled and observable on `vane://inspector`.

#[derive(Debug, Clone)]
pub struct VModuloDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub status: &'static str,
    pub isolated: bool,
    pub detail: String,
}

#[derive(Debug, Clone)]
pub struct VModuloRuntime {
    pub modules: Vec<VModuloDescriptor>,
    pub active_count: usize,
    pub isolated_count: usize,
}

#[allow(clippy::too_many_arguments)]
pub fn build_vmodulo_runtime(
    vengine_ver: &str,
    render_mode_label: &str,
    native_tab_count: usize,
    renderer_procs: usize,
    active_tabs: usize,
    sleeping_tabs: usize,
    drm_enabled: bool,
    acoustics_enabled: bool,
    shield_enabled: bool,
    blocked_total: u64,
    ext_count: usize,
    ext_high_risk: usize,
) -> VModuloRuntime {
    let modules = vec![
        VModuloDescriptor {
            id: "vrenderm",
            name: "vRenderM",
            category: "Rendering",
            status: if native_tab_count > 0 { "CEF OSR Active" } else { "Isolated" },
            isolated: true,
            detail: format!(
                "VaneSDK v0.4.1 · vEngine {vengine_ver} · D3D11 GPU OSR · Dirty-Rect Partial Upload · Smooth Scroll · vEngineWorker.exe · {render_mode_label} · {native_tab_count} CEF / {renderer_procs} proc(s)"
            ),
        },
        VModuloDescriptor {
            id: "velements",
            name: "vElements",
            category: "UI Engine",
            status: "Adaptive",
            isolated: false,
            detail: "Persistent adaptive layout budgets, responsive breakpoints & GPU native chrome".to_string(),
        },
        VModuloDescriptor {
            id: "vmedia",
            name: "vMedia",
            category: "Media",
            status: if drm_enabled { "DRM Ready" } else { "Active" },
            isolated: false,
            detail: "Hardware-accelerated video pipe, Auto-PiP, Media Session & protected streaming".to_string(),
        },
        VModuloDescriptor {
            id: "vaudio",
            name: "vAudio",
            category: "Audio",
            status: if acoustics_enabled { "Online" } else { "Bypassed" },
            isolated: false,
            detail: "Direct CEF PCM -> Vane Acoustics 10-band biquad EQ, 380 µs ITD crossfeed, stereo width, soft limiter & 32-band FFT".to_string(),
        },
        VModuloDescriptor {
            id: "vmotion",
            name: "vMotion",
            category: "Compositor",
            status: "Active",
            isolated: false,
            detail: "Critically damped harmonic spring physics (Snappy / Fluid / Sweet / Silky) & zero-flash bounds sync".to_string(),
        },
        VModuloDescriptor {
            id: "vnet",
            name: "vNet",
            category: "Network",
            status: "Isolated",
            isolated: true,
            detail: "VaneSDK vNet (TLS 1.2/1.3, HTTP/2, Gzip/Deflate, Cookies, DoH) · O(labels) VNetRuleTrie & multi-download engine".to_string(),
        },
        VModuloDescriptor {
            id: "vshield",
            name: "vShield",
            category: "Security",
            status: if shield_enabled { "Guarded" } else { "Paused" },
            isolated: true,
            detail: format!(
                "{blocked_total} tracker/ad event(s) blocked · Pre-socket CEF network hook (MV3 immune) & pop-under auto-closer"
            ),
        },
        VModuloDescriptor {
            id: "vvault",
            name: "vVault",
            category: "Security",
            status: "Encrypted",
            isolated: true,
            detail: "DPAPI-encrypted local password vault, TOTP 2FA authenticator & secure wallet".to_string(),
        },
        VModuloDescriptor {
            id: "vextensions",
            name: "vExtensions",
            category: "Extensibility",
            status: if ext_high_risk > 0 { "Audit Notice" } else { "Guarded" },
            isolated: true,
            detail: format!(
                "{ext_count} package(s) · Pure-Rust CRX3 unpacker, permission risk review & per-site host toggle"
            ),
        },
        VModuloDescriptor {
            id: "vworkspace",
            name: "vWorkspace",
            category: "Productivity",
            status: "Active",
            isolated: false,
            detail: format!(
                "{active_tabs} active / {sleeping_tabs} sleeping tab(s) · Auto-group rules, Split View, Notes & PDF Studio"
            ),
        },
    ];

    let active_count = modules.len();
    let isolated_count = modules.iter().filter(|m| m.isolated).count();
    VModuloRuntime {
        modules,
        active_count,
        isolated_count,
    }
}

/// Pure `VaneOS` -> `vEngine` -> `vModulo` 3-tier architecture SVG schematic.
pub fn vmodulo_schematic_svg() -> &'static str {
    r##"<svg viewBox="0 0 820 278" width="100%" style="display:block;max-width:100%;height:auto;" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="vosGrad" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#0F172A" stop-opacity="0.14"/>
      <stop offset="50%" stop-color="#2563EB" stop-opacity="0.16"/>
      <stop offset="100%" stop-color="#0F172A" stop-opacity="0.14"/>
    </linearGradient>
    <linearGradient id="vmGrad" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0%" stop-color="#3B82F6" stop-opacity="0.16"/>
      <stop offset="50%" stop-color="#8B5CF6" stop-opacity="0.14"/>
      <stop offset="100%" stop-color="#10B981" stop-opacity="0.16"/>
    </linearGradient>
    <marker id="vmArr" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M 0 1 L 8 5 L 0 9 z" fill="currentColor" opacity="0.5"/>
    </marker>
  </defs>
  <!-- Tier 1: VaneOS -->
  <rect x="6" y="6" width="808" height="44" rx="12" fill="url(#vosGrad)" stroke="#2563EB" stroke-opacity="0.4"/>
  <text x="410" y="25" text-anchor="middle" font-family="system-ui,-apple-system,Segoe UI,sans-serif" font-size="13" font-weight="800" fill="currentColor" letter-spacing="0.04em">VaneOS</text>
  <text x="410" y="40" text-anchor="middle" font-family="system-ui,-apple-system,Segoe UI,sans-serif" font-size="9.8" fill="currentColor" opacity="0.68">Browser Operating Environment · Zero Telemetry · Pure-Rust Desktop Shell</text>

  <line x1="410" y1="50" x2="410" y2="62" stroke="currentColor" stroke-opacity="0.4" stroke-width="1.4" marker-end="url(#vmArr)"/>

  <!-- Tier 2: vEngine -->
  <rect x="18" y="64" width="784" height="44" rx="11" fill="url(#vmGrad)" stroke="currentColor" stroke-opacity="0.22"/>
  <text x="410" y="83" text-anchor="middle" font-family="system-ui,-apple-system,Segoe UI,sans-serif" font-size="12" font-weight="800" fill="currentColor" letter-spacing="0.03em">vEngine Core · VaneSDK v0.3 · vModulo Orchestrator</text>
  <text x="410" y="98" text-anchor="middle" font-family="system-ui,-apple-system,Segoe UI,sans-serif" font-size="9.6" fill="currentColor" opacity="0.65">Native vRenderM migration bus · Isolated per-site execution · Adaptive state persistence</text>

  <g font-family="system-ui,-apple-system,Segoe UI,sans-serif" text-anchor="middle">
    <!-- Row 1: Core Rendering, UI & Media Modules -->
    <rect x="14" y="126" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#3B82F6" stroke-opacity="0.65"/>
    <text x="89" y="150" font-size="12" font-weight="700" fill="currentColor">vRenderM</text>
    <text x="89" y="168" font-size="9.4" fill="currentColor" opacity="0.64">vHTML5 · vCSS · vJS · taffy</text>

    <rect x="174" y="126" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#06B6D4" stroke-opacity="0.65"/>
    <text x="249" y="150" font-size="12" font-weight="700" fill="currentColor">vElements</text>
    <text x="249" y="168" font-size="9.4" fill="currentColor" opacity="0.64">Adaptive UI · Budgets</text>

    <rect x="334" y="126" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#6366F1" stroke-opacity="0.6"/>
    <text x="409" y="150" font-size="12" font-weight="700" fill="currentColor">vMedia</text>
    <text x="409" y="168" font-size="9.4" fill="currentColor" opacity="0.64">Video · PiP · DRM Stream</text>

    <rect x="494" y="126" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#F59E0B" stroke-opacity="0.65"/>
    <text x="569" y="150" font-size="12" font-weight="700" fill="currentColor">vAudio</text>
    <text x="569" y="168" font-size="9.4" fill="currentColor" opacity="0.64">6ch HRTF · ITD · 32-FFT</text>

    <rect x="654" y="126" width="152" height="58" rx="10" fill="var(--card,#fff)" stroke="#EC4899" stroke-opacity="0.6"/>
    <text x="730" y="150" font-size="12" font-weight="700" fill="currentColor">vMotion</text>
    <text x="730" y="168" font-size="9.4" fill="currentColor" opacity="0.64">Springs · Zero-Flash Sync</text>

    <!-- Vertical connectors from vEngine Orchestrator -->
    <line x1="89" y1="108" x2="89" y2="124" stroke="currentColor" stroke-opacity="0.35" stroke-width="1.3" marker-end="url(#vmArr)"/>
    <line x1="249" y1="108" x2="249" y2="124" stroke="currentColor" stroke-opacity="0.35" stroke-width="1.3" marker-end="url(#vmArr)"/>
    <line x1="409" y1="108" x2="409" y2="124" stroke="currentColor" stroke-opacity="0.35" stroke-width="1.3" marker-end="url(#vmArr)"/>
    <line x1="569" y1="108" x2="569" y2="124" stroke="currentColor" stroke-opacity="0.35" stroke-width="1.3" marker-end="url(#vmArr)"/>
    <line x1="730" y1="108" x2="730" y2="124" stroke="currentColor" stroke-opacity="0.35" stroke-width="1.3" marker-end="url(#vmArr)"/>

    <!-- Row 2: Network, Security, Extensibility & Productivity Modules -->
    <rect x="14" y="204" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#10B981" stroke-opacity="0.6"/>
    <text x="89" y="228" font-size="12" font-weight="700" fill="currentColor">vNet</text>
    <text x="89" y="246" font-size="9.4" fill="currentColor" opacity="0.64">WinHTTP · DoH · Rule Trie</text>

    <rect x="174" y="204" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#16A34A" stroke-opacity="0.55"/>
    <text x="249" y="228" font-size="12" font-weight="700" fill="currentColor">vShield</text>
    <text x="249" y="246" font-size="9.4" fill="currentColor" opacity="0.64">Zapper · Filters · Guard</text>

    <rect x="334" y="204" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#7C3AED" stroke-opacity="0.55"/>
    <text x="409" y="228" font-size="12" font-weight="700" fill="currentColor">vVault</text>
    <text x="409" y="246" font-size="9.4" fill="currentColor" opacity="0.64">DPAPI · TOTP 2FA · Wallet</text>

    <rect x="494" y="204" width="150" height="58" rx="10" fill="var(--card,#fff)" stroke="#0EA5E9" stroke-opacity="0.55"/>
    <text x="569" y="228" font-size="12" font-weight="700" fill="currentColor">vExtensions</text>
    <text x="569" y="246" font-size="9.4" fill="currentColor" opacity="0.64">CRX3 Sandbox · Risk Audit</text>

    <rect x="654" y="204" width="152" height="58" rx="10" fill="var(--card,#fff)" stroke="#64748B" stroke-opacity="0.55"/>
    <text x="730" y="228" font-size="12" font-weight="700" fill="currentColor">vWorkspace</text>
    <text x="730" y="246" font-size="9.4" fill="currentColor" opacity="0.64">Groups · Split · Notes · PDF</text>

    <line x1="89" y1="184" x2="89" y2="202" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="3 2"/>
    <line x1="249" y1="184" x2="249" y2="202" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="3 2"/>
    <line x1="409" y1="184" x2="409" y2="202" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="3 2"/>
    <line x1="569" y1="184" x2="569" y2="202" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="3 2"/>
    <line x1="730" y1="184" x2="730" y2="202" stroke="currentColor" stroke-opacity="0.28" stroke-dasharray="3 2"/>
  </g>
</svg>"##
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_ten_vmodulo_modules_under_vaneos() {
        let rt = build_vmodulo_runtime("1.6.8", "Hybrid Migration", 1, 8, 4, 2, true, true, true, 42, 3, 0);
        assert_eq!(rt.active_count, 10);
        assert_eq!(rt.isolated_count, 5);
        assert_eq!(rt.modules[0].name, "vRenderM");
        assert_eq!(rt.modules[0].status, "CEF OSR Active");
        assert_eq!(rt.modules[1].name, "vElements");
        assert_eq!(rt.modules[2].name, "vMedia");
        assert_eq!(rt.modules[3].name, "vAudio");
        assert_eq!(rt.modules[4].name, "vMotion");
        assert_eq!(rt.modules[5].name, "vNet");
        assert_eq!(rt.modules[6].name, "vShield");
        assert_eq!(rt.modules[7].name, "vVault");
        assert_eq!(rt.modules[8].name, "vExtensions");
        assert_eq!(rt.modules[9].name, "vWorkspace");
    }

    #[test]
    fn schematic_uses_pure_vaneos_vengine_vmodulo_hierarchy() {
        let svg = vmodulo_schematic_svg();
        for token in [
            "VaneOS",
            "vEngine",
            "vModulo",
            "vRenderM",
            "vElements",
            "vMedia",
            "vAudio",
            "vMotion",
            "vNet",
            "vShield",
            "vVault",
            "vExtensions",
            "vWorkspace",
        ] {
            assert!(svg.contains(token), "missing {token}");
        }
        assert!(!svg.to_ascii_lowercase().contains("chromium"));
        assert!(!svg.to_ascii_lowercase().contains("webview2"));
    }
}
