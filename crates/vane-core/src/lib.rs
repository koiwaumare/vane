pub mod command;
pub mod extensions;
pub mod model;
pub mod notes;
pub mod router;
pub mod shield;
pub mod store;
pub mod url_util;
pub mod vault;

pub use command::{evaluate_command, CommandAnswer, CommandKind, FALLBACK_FX_RATES_USD};
pub use extensions::{
    match_chrome_pattern, scan_extensions_dir, ExtensionAudit, ExtensionError, ExtensionManifest,
    ExtensionRiskLevel, LoadedExtension,
};
pub use model::{
    default_auto_group_rules, AccentTheme, AppStateSnapshot, AudioSpatialMode, AutoGroupRule,
    BlockedEvent, Bookmark, BookmarkFolder, ButtonMaterialStyle, CaptureEntry, DnsProvider,
    DownloadEntry, DownloadStatus, HistoryEntry, NewsFeedMode, PaneFocus, RecognizedSongEntry,
    SearchEngine,
    SecurityLevel, ShieldConfig, SplitViewState, StartupMode, Tab, TabGroup, TabGroupColor,
    ThemeMode, VElementsDensity, VEngineBackend, VEngineRenderMode, VeilRegion, VeilSearchEngine,
    WindowSurfaceStyle,
};
pub use notes::{load_notes, save_notes_atomic, NoteFolder, NoteItem, NotesStore};
pub use router::suspend_idle_tabs;
pub use shield::{SecurityDefenseConfig, ShieldEngine};
pub use store::{load_state, save_state_atomic, LoadOutcome, STATE_VERSION};
pub use url_util::{
    extract_host, is_vane_url, normalize_input_url, normalize_input_url_for_veil,
    normalize_input_url_with_engine, resolve_quick_search_url, short_title_for_url,
    site_search_label,
};
pub use vault::{
    decode_base32, generate_totp, parse_otpauth_uri, PasswordEntry, TotpEntry, VaultData,
    WalletEntry, WalletKind,
};
