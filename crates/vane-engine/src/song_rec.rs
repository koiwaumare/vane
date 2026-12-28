//! Vane Listen — pure-Rust live acoustic fingerprinting and song recognition.
//!
//! Captures live system/browser playback directly from `AudioSpectrumCapture`
//! (16 kHz mono PCM via loopback — no microphone required), computes a compact
//! spectral-peak constellation signature using `rustfft`, and queries an
//! always-updated online music catalog over WinHTTP HTTPS.

use rustfft::{num_complex::Complex, FftPlanner};
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::audio_viz::AudioSpectrumCapture;

const DATA_URI_PREFIX: &str = "data:audio/vnd.shazam.sig;base64,";
const HEADER_MAGIC: u32 = 0xcafe_2580;
const HEADER_SECOND_MAGIC: u32 = 0x9411_9c00;
const HEADER_FIXED_VALUE: u32 = 0x007c_0000;
const SAMPLE_RATE_ID_SHIFT: u32 = 27;
const BODY_MAGIC: u32 = 0x4000_0000;
const BAND_MARKER_BASE: u32 = 0x6003_0040;
const FRAME_ESCAPE: u8 = 0xff;

pub const SAMPLE_RATE_HZ: u32 = 16000;
const FRAME_LENGTH: usize = 2048;
const HOP_LENGTH: usize = 128;
const BIN_COUNT: usize = FRAME_LENGTH / 2 + 1;
const HISTORY_LENGTH: usize = 256;
const PEAK_LAG: usize = 45;
const REFERENCE_LAG: usize = 48;
const FREQUENCY_NEIGHBOUR_DISTANCES: [usize; 4] = [2, 3, 6, 9];
const TIME_NEIGHBOUR_DISTANCES: [usize; 7] = [4, 7, 14, 21, 28, 35, 42];
const SPREAD_BACK_LAGS: [usize; 3] = [1, 3, 6];
const FIRST_PEAK_BIN: usize = 10;
const LAST_PEAK_BIN: usize = 1014;
const MIN_PEAK_POWER: f32 = 1.0 / 64.0;
const REFINED_BIN_HZ_NUMERATOR: u32 = 125;
const REFINED_BIN_HZ_DENOMINATOR: u32 = 1024;

#[derive(Debug, Clone)]
pub struct SongMatch {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub genre: String,
    pub year: String,
    pub cover_url: String,
    pub track_url: String,
    pub cover_rgba: Option<(u32, u32, Vec<u8>)>,
}

#[derive(Debug, Clone)]
pub enum SongRecEvent {
    Listening {
        elapsed_secs: f32,
        rms: f32,
        audio_detected: bool,
    },
    Matching {
        pass: u8,
    },
    Matched(SongMatch),
    NoAudio(String),
    NoMatch(String),
    Error(String),
    Cancelled,
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq, PartialOrd, Ord)]
pub enum FrequencyBand {
    Hz250To520 = 0,
    Hz520To1450 = 1,
    Hz1450To3500 = 2,
    Hz3500To5500 = 3,
}

impl FrequencyBand {
    pub fn containing(frequency_hz: u32) -> Option<Self> {
        match frequency_hz {
            250..=519 => Some(Self::Hz250To520),
            520..=1449 => Some(Self::Hz520To1450),
            1450..=3499 => Some(Self::Hz1450To3500),
            3500..=5500 => Some(Self::Hz3500To5500),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FrequencyPeak {
    pub frame: u32,
    pub magnitude: u16,
    pub refined_bin: u16,
}

pub struct Fingerprint {
    pub sample_rate_hz: u32,
    pub sample_count: u32,
    pub peaks_by_band: HashMap<FrequencyBand, Vec<FrequencyPeak>>,
}

impl Fingerprint {
    pub fn duration_ms(&self) -> u32 {
        (self.sample_count as f32 / self.sample_rate_hz as f32 * 1000.0) as u32
    }

    pub fn peak_count(&self) -> usize {
        self.peaks_by_band.values().map(Vec::len).sum()
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut bands: Vec<_> = self.peaks_by_band.iter().collect();
        bands.sort_by_key(|(b, _)| **b);

        let mut body = Vec::new();
        for (band, peaks) in bands {
            let encoded = encode_peaks(peaks);
            body.extend_from_slice(&(BAND_MARKER_BASE + *band as u32).to_le_bytes());
            body.extend_from_slice(&(encoded.len() as u32).to_le_bytes());
            body.extend_from_slice(&encoded);
            while body.len() % 4 != 0 {
                body.push(0);
            }
        }

        let body_length = (body.len() + 8) as u32;
        let padded_sample_count = self.sample_count + self.sample_rate_hz * 24 / 100;
        let sr_id = match self.sample_rate_hz {
            8000 => 1u32,
            11025 => 2,
            16000 => 3,
            32000 => 4,
            44100 => 5,
            48000 => 6,
            _ => 3,
        };

        let words = [
            HEADER_MAGIC,
            0,
            body_length,
            HEADER_SECOND_MAGIC,
            0,
            0,
            0,
            sr_id << SAMPLE_RATE_ID_SHIFT,
            0,
            0,
            padded_sample_count,
            HEADER_FIXED_VALUE,
            BODY_MAGIC,
            body_length,
        ];

        let mut signature = Vec::with_capacity(48 + body_length as usize);
        for word in words {
            signature.extend_from_slice(&word.to_le_bytes());
        }
        signature.extend_from_slice(&body);

        let checksum = crc32_ieee(&signature[8..]);
        signature[4..8].copy_from_slice(&checksum.to_le_bytes());
        signature
    }

    pub fn to_data_uri(&self) -> String {
        format!("{DATA_URI_PREFIX}{}", base64_encode(&self.encode()))
    }
}

fn encode_peaks(peaks: &[FrequencyPeak]) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(peaks.len() * 5);
    let mut previous_frame = 0u32;
    for peak in peaks {
        if peak.frame < previous_frame {
            continue;
        }
        let mut delta = peak.frame - previous_frame;
        if delta >= u32::from(FRAME_ESCAPE) {
            encoded.push(FRAME_ESCAPE);
            encoded.extend_from_slice(&peak.frame.to_le_bytes());
            delta = 0;
        }
        encoded.push(delta as u8);
        encoded.extend_from_slice(&peak.magnitude.to_le_bytes());
        encoded.extend_from_slice(&peak.refined_bin.to_le_bytes());
        previous_frame = peak.frame;
    }
    encoded
}

/// Standard IEEE 802.3 CRC-32 checksum (`0xEDB88320` reflected polynomial).
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffff_u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xedb8_8320 & mask);
        }
    }
    !crc
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((input.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i];
        let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

#[derive(Clone)]
struct Frame {
    power: [f32; BIN_COUNT],
    spread: [f32; BIN_COUNT],
}

struct History {
    frames: Vec<Frame>,
    count: usize,
}

impl History {
    fn slot(&self, lag: usize) -> usize {
        (self.count + HISTORY_LENGTH - 1 - lag) % HISTORY_LENGTH
    }

    fn ago(&self, lag: usize) -> &Frame {
        &self.frames[self.slot(lag)]
    }

    fn ago_mut(&mut self, lag: usize) -> &mut Frame {
        let s = self.slot(lag);
        &mut self.frames[s]
    }
}

fn hann_window() -> Vec<f32> {
    let period = (FRAME_LENGTH + 1) as f64;
    (1..=FRAME_LENGTH)
        .map(|pos| (PI * pos as f64 / period).sin().powi(2) as f32)
        .collect()
}

fn log_magnitude(power: f32) -> f32 {
    power.ln().max(1.0 / 64.0) * 1477.3 + 6144.0
}

fn refine_bin(bin: usize, below: f32, peak: f32, above: f32) -> u16 {
    let curvature = peak * 2.0 - below - above;
    if curvature.abs() < 1e-6 {
        return (bin as i32 * 64) as u16;
    }
    let vertex_offset = (above - below) * 32.0 / curvature;
    ((bin as i32 * 64) + vertex_offset as i32).max(0) as u16
}

/// Computes an acoustic landmark fingerprint directly from 16 kHz mono `i16` PCM samples.
pub fn fingerprint_pcm_16k(samples: &[i16]) -> Fingerprint {
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FRAME_LENGTH);
    let window = hann_window();
    let mut fft_buf = vec![Complex::new(0.0_f32, 0.0_f32); FRAME_LENGTH];
    let mut ring = [0_i16; FRAME_LENGTH];
    let silence = Frame {
        power: [0.0; BIN_COUNT],
        spread: [0.0; BIN_COUNT],
    };
    let mut history = History {
        frames: vec![silence; HISTORY_LENGTH],
        count: 0,
    };
    let mut peaks: HashMap<FrequencyBand, Vec<FrequencyPeak>> = HashMap::new();

    for hop in samples.chunks_exact(HOP_LENGTH) {
        ring.copy_within(HOP_LENGTH.., 0);
        ring[FRAME_LENGTH - HOP_LENGTH..].copy_from_slice(hop);

        for i in 0..FRAME_LENGTH {
            fft_buf[i] = Complex::new(ring[i] as f32 * window[i], 0.0);
        }
        fft.process(&mut fft_buf);

        let mut power = [0.0_f32; BIN_COUNT];
        for (dst, c) in power.iter_mut().zip(fft_buf.iter().take(BIN_COUNT)) {
            *dst = (c.norm_sqr() / 131072.0).max(1e-10);
        }

        let mut spread = power;
        for (bin, triple) in power.windows(3).enumerate() {
            spread[bin] = triple[0].max(triple[1]).max(triple[2]);
        }

        history.count += 1;
        for lag in SPREAD_BACK_LAGS {
            let earlier = &mut history.ago_mut(lag).spread;
            for (ev, &v) in earlier.iter_mut().zip(&spread) {
                *ev = ev.max(v);
            }
        }
        *history.ago_mut(0) = Frame { power, spread };

        if history.count > PEAK_LAG {
            pick_peaks(&history, &mut peaks);
        }
    }

    Fingerprint {
        sample_rate_hz: SAMPLE_RATE_HZ,
        sample_count: samples.len() as u32,
        peaks_by_band: peaks,
    }
}

fn pick_peaks(history: &History, peaks: &mut HashMap<FrequencyBand, Vec<FrequencyPeak>>) {
    let frame_index = (history.count - 1 - PEAK_LAG) as u32;
    let candidate = &history.ago(PEAK_LAG).power;
    let reference = &history.ago(REFERENCE_LAG).spread;

    for bin in FIRST_PEAK_BIN..=LAST_PEAK_BIN {
        let power = candidate[bin];
        let below = bin - 1;
        if power < MIN_PEAK_POWER || power < reference[below] {
            continue;
        }
        let beats_freq = FREQUENCY_NEIGHBOUR_DISTANCES
            .iter()
            .all(|d| power > reference[below - d] && power > reference[below + d]);
        if !beats_freq {
            continue;
        }
        let beats_time = TIME_NEIGHBOUR_DISTANCES.iter().all(|d| {
            power > history.ago(REFERENCE_LAG - d).spread[below]
                && power > history.ago(REFERENCE_LAG + d).spread[below]
        });
        if !beats_time {
            continue;
        }
        let mag = log_magnitude(power);
        let refined_bin = refine_bin(
            bin,
            log_magnitude(candidate[bin - 1]),
            mag,
            log_magnitude(candidate[bin + 1]),
        );
        let freq_hz =
            u32::from(refined_bin) * REFINED_BIN_HZ_NUMERATOR / REFINED_BIN_HZ_DENOMINATOR;
        let Some(band) = FrequencyBand::containing(freq_hz) else {
            continue;
        };
        peaks.entry(band).or_default().push(FrequencyPeak {
            frame: frame_index,
            magnitude: mag.clamp(0.0, u16::MAX as f32) as u16,
            refined_bin,
        });
    }
}

/// Parses a recognition JSON response into a structured `SongMatch`.
pub fn parse_recognition_response(raw: &str) -> Option<SongMatch> {
    let val: serde_json::Value = serde_json::from_str(raw).ok()?;
    let track = val.get("track")?;
    let title = track
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())?
        .to_string();
    let artist = track
        .get("subtitle")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let genre = track
        .get("genres")
        .and_then(|g| g.get("primary"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let cover_url = track
        .get("images")
        .and_then(|i| i.get("coverarthq").or_else(|| i.get("coverart")))
        .and_then(|v| v.as_str())
        .filter(|u| u.starts_with("https://"))
        .unwrap_or("")
        .to_string();
    let track_url = track
        .get("url")
        .and_then(|v| v.as_str())
        .filter(|u| u.starts_with("https://"))
        .unwrap_or("")
        .to_string();

    let mut album = String::new();
    let mut year = String::new();
    if let Some(sections) = track.get("sections").and_then(|v| v.as_array()) {
        for sec in sections {
            if sec.get("type").and_then(|v| v.as_str()) != Some("SONG") {
                continue;
            }
            if let Some(meta) = sec.get("metadata").and_then(|v| v.as_array()) {
                for item in meta {
                    let t = item.get("title").and_then(|v| v.as_str()).unwrap_or("");
                    let txt = item.get("text").and_then(|v| v.as_str()).unwrap_or("").trim();
                    if t.eq_ignore_ascii_case("Album") && album.is_empty() {
                        album = txt.to_string();
                    } else if t.eq_ignore_ascii_case("Released") && year.is_empty() {
                        year = txt.to_string();
                    }
                }
            }
        }
    }

    Some(SongMatch {
        title,
        artist,
        album,
        genre,
        year,
        cover_url,
        track_url,
        cover_rgba: None,
    })
}

fn generate_uuid_v4_upper(seed: u64) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x1234_5678_9abc_def0);
    let mut x = nanos ^ seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut next_u64 = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut b = [0u8; 16];
    b[..8].copy_from_slice(&next_u64().to_le_bytes());
    b[8..].copy_from_slice(&next_u64().to_le_bytes());
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    format!(
        "{:02X}{:02X}{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}",
        b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
    )
}

#[cfg(windows)]
fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(core::iter::once(0)).collect()
}

#[cfg(windows)]
fn query_song_catalog(fp: &Fingerprint) -> Result<Option<SongMatch>, String> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        WINHTTP_FLAG_SECURE,
    };

    let uuid1 = generate_uuid_v4_upper(0xA1B2_C3D4);
    let uuid2 = generate_uuid_v4_upper(0xE5F6_0718);
    let ts_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| u64::try_from(d.as_millis()).unwrap_or(0))
        .unwrap_or(0);

    let payload = serde_json::json!({
        "timezone": "Europe/Paris",
        "signature": {
            "uri": fp.to_data_uri(),
            "samplems": fp.duration_ms(),
        },
        "timestamp": ts_ms,
        "context": {},
        "geolocation": {},
    });
    let body_bytes = serde_json::to_vec(&payload).map_err(|e| format!("Encode error: {e}"))?;

    let ua = to_wide_null("Dalvik/2.1.0 (Linux; U; Android 5.0.2; VS980 4G Build/LRX22G)");
    let host_w = to_wide_null("amp.shazam.com");
    let verb_w = to_wide_null("POST");
    let path = format!(
        "/discovery/v5/en/US/iphone/-/tag/{uuid1}/{uuid2}?sync=true&webv3=true&sampling=true&connected=&shazamapiversion=v3&sharehub=true&hubv5minorversion=v5.1&hidelb=true&video=v3"
    );
    let path_w = to_wide_null(&path);
    let headers_w = to_wide_null(
        "Content-Type: application/json\r\nX-Shazam-Platform: IPHONE\r\nX-Shazam-AppVersion: 14.1.0\r\nAccept: */*\r\nAccept-Language: en-US\r\n",
    );

    let mut resp_bytes = Vec::new();
    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("Could not open recognition network session".to_string());
        }
        let _ = WinHttpSetTimeouts(session, 4500, 5000, 7000, 9000);

        let conn = WinHttpConnect(session, host_w.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err("Could not reach song recognition service".to_string());
        }

        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("Failed to prepare recognition request".to_string());
        }

        let ok = WinHttpSendRequest(
            req,
            headers_w.as_ptr(),
            headers_w.len().saturating_sub(1) as u32,
            body_bytes.as_ptr().cast(),
            body_bytes.len() as u32,
            body_bytes.len() as u32,
            0,
        ) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0;

        if ok {
            let mut chunk = [0u8; 8192];
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let want = (avail as usize).min(chunk.len()) as u32;
                let mut read: u32 = 0;
                if WinHttpReadData(req, chunk.as_mut_ptr().cast(), want, &mut read) == 0 || read == 0 {
                    break;
                }
                resp_bytes.extend_from_slice(&chunk[..read as usize]);
                if resp_bytes.len() > 2 * 1024 * 1024 {
                    break;
                }
            }
        }
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);

        if !ok {
            return Err("Recognition request failed (check internet connection)".to_string());
        }
    }

    let text = String::from_utf8_lossy(&resp_bytes);
    let mut parsed = parse_recognition_response(&text);
    if let Some(ref mut m) = parsed {
        if !m.cover_url.is_empty() {
            m.cover_rgba = fetch_cover_rgba(&m.cover_url);
        }
    }
    Ok(parsed)
}

#[cfg(not(windows))]
fn query_song_catalog(_fp: &Fingerprint) -> Result<Option<SongMatch>, String> {
    Err("Song recognition is currently supported on Windows".to_string())
}

#[cfg(windows)]
fn fetch_cover_rgba(cover_url: &str) -> Option<(u32, u32, Vec<u8>)> {
    use core::ptr;
    use windows_sys::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
        WinHttpQueryDataAvailable, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    };

    let parsed = url::Url::parse(cover_url).ok()?;
    if parsed.scheme() != "https" {
        return None;
    }
    let host = parsed.host_str()?;
    let port = parsed.port().unwrap_or(443);
    let mut path = parsed.path().to_string();
    if let Some(q) = parsed.query() {
        path.push('?');
        path.push_str(q);
    }

    let ua = to_wide_null("VaneBrowser/1.6");
    let host_w = to_wide_null(host);
    let verb_w = to_wide_null("GET");
    let path_w = to_wide_null(&path);

    let mut bytes = Vec::new();
    unsafe {
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let _ = WinHttpSetTimeouts(session, 2500, 2500, 3000, 4000);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return None;
        }
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return None;
        }
        if WinHttpSendRequest(req, ptr::null(), 0, ptr::null(), 0, 0, 0) != 0
            && WinHttpReceiveResponse(req, ptr::null_mut()) != 0
        {
            let mut chunk = [0u8; 8192];
            loop {
                let mut avail: u32 = 0;
                if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                    break;
                }
                let want = (avail as usize).min(chunk.len()) as u32;
                let mut read: u32 = 0;
                if WinHttpReadData(req, chunk.as_mut_ptr().cast(), want, &mut read) == 0 || read == 0 {
                    break;
                }
                bytes.extend_from_slice(&chunk[..read as usize]);
                if bytes.len() > 2 * 1024 * 1024 {
                    break;
                }
            }
        }
        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);
    }

    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(&bytes).ok()?.into_rgba8();
    let resized = if img.width() > 160 || img.height() > 160 {
        image::imageops::resize(&img, 160, 160, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    Some((resized.width(), resized.height(), resized.into_raw()))
}

pub struct SongRecognizer {
    tx: Sender<SongRecEvent>,
    rx: Receiver<SongRecEvent>,
    cancel_flag: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    repaint: Arc<dyn Fn() + Send + Sync>,
}

impl SongRecognizer {
    pub fn new(repaint: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (tx, rx) = mpsc::channel::<SongRecEvent>();
        Self {
            tx,
            rx,
            cancel_flag: Arc::new(Mutex::new(None)),
            repaint,
        }
    }

    pub fn cancel(&self) {
        if let Ok(mut guard) = self.cancel_flag.lock() {
            if let Some(flag) = guard.take() {
                flag.store(true, Ordering::SeqCst);
            }
        }
    }

    pub fn start_listening(&self, capture: Arc<AudioSpectrumCapture>) {
        self.cancel();
        let cancel = Arc::new(AtomicBool::new(false));
        if let Ok(mut guard) = self.cancel_flag.lock() {
            *guard = Some(Arc::clone(&cancel));
        }

        let tx = self.tx.clone();
        let rp = Arc::clone(&self.repaint);
        thread::Builder::new()
            .name("vane-song-rec".to_string())
            .spawn(move || {
                run_recognition_session(capture, cancel, tx, rp);
            })
            .ok();
    }

    pub fn poll(&self) -> Vec<SongRecEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }
}

fn run_recognition_session(
    capture: Arc<AudioSpectrumCapture>,
    cancel: Arc<AtomicBool>,
    tx: Sender<SongRecEvent>,
    repaint: Arc<dyn Fn() + Send + Sync>,
) {
    capture.begin_song_capture(9.5);
    let started = Instant::now();
    let mut pass1_done = false;
    let mut max_rms_seen = 0.0_f32;
    let mut last_ui_emit = Instant::now() - Duration::from_secs(1);

    loop {
        if cancel.load(Ordering::SeqCst) {
            capture.stop_song_capture();
            let _ = tx.send(SongRecEvent::Cancelled);
            (repaint)();
            return;
        }

        thread::sleep(Duration::from_millis(85));
        let elapsed = started.elapsed().as_secs_f32();
        let snap = capture.snapshot();
        if snap.rms > max_rms_seen {
            max_rms_seen = snap.rms;
        }
        let audio_detected = max_rms_seen > 0.0022 || snap.active;

        if last_ui_emit.elapsed() >= Duration::from_millis(95) {
            last_ui_emit = Instant::now();
            let _ = tx.send(SongRecEvent::Listening {
                elapsed_secs: elapsed,
                rms: snap.rms,
                audio_detected,
            });
            (repaint)();
        }

        // Pass 1 at 4.5s once we have real audio
        if !pass1_done && elapsed >= 4.5 {
            pass1_done = true;
            let (samples, peak_rms) = capture.snapshot_song_pcm();
            if peak_rms > 0.0018 && samples.len() >= (SAMPLE_RATE_HZ as usize * 3) {
                let _ = tx.send(SongRecEvent::Matching { pass: 1 });
                (repaint)();
                let fp = fingerprint_pcm_16k(&samples);
                if fp.peak_count() >= 12 {
                    match query_song_catalog(&fp) {
                        Ok(Some(m)) => {
                            capture.stop_song_capture();
                            let _ = tx.send(SongRecEvent::Matched(m));
                            (repaint)();
                            return;
                        }
                        Ok(None) => {}
                        Err(e) => {
                            capture.stop_song_capture();
                            let _ = tx.send(SongRecEvent::Error(e));
                            (repaint)();
                            return;
                        }
                    }
                }
            }
        }

        // Stop early if completely silent after 6.5s
        if elapsed >= 6.5 && !audio_detected {
            let (_, peak_rms) = capture.snapshot_song_pcm();
            if peak_rms <= 0.0018 {
                capture.stop_song_capture();
                let _ = tx.send(SongRecEvent::NoAudio(
                    "No audio detected — play a video or track in any tab and try again."
                        .to_string(),
                ));
                (repaint)();
                return;
            }
        }

        // Pass 2 at 8.5s with full accumulated window
        if elapsed >= 8.5 {
            let (samples, peak_rms) = capture.snapshot_song_pcm();
            capture.stop_song_capture();
            if peak_rms <= 0.0018 || samples.len() < (SAMPLE_RATE_HZ as usize * 2) {
                let _ = tx.send(SongRecEvent::NoAudio(
                    "No audio detected — play a video or track in any tab and try again."
                        .to_string(),
                ));
                (repaint)();
                return;
            }
            let _ = tx.send(SongRecEvent::Matching { pass: 2 });
            (repaint)();
            let fp = fingerprint_pcm_16k(&samples);
            match query_song_catalog(&fp) {
                Ok(Some(m)) => {
                    let _ = tx.send(SongRecEvent::Matched(m));
                }
                Ok(None) => {
                    let _ = tx.send(SongRecEvent::NoMatch(
                        "Couldn't identify this track — try again during vocals or chorus."
                            .to_string(),
                    ));
                }
                Err(e) => {
                    let _ = tx.send(SongRecEvent::Error(e));
                }
            }
            (repaint)();
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc32_matches_standard_check_value() {
        assert_eq!(crc32_ieee(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn fingerprint_header_magic_length_and_crc32_are_valid() {
        let mut peaks_by_band = HashMap::new();
        peaks_by_band.insert(
            FrequencyBand::Hz520To1450,
            vec![
                FrequencyPeak {
                    frame: 10,
                    magnitude: 18000,
                    refined_bin: 8192,
                },
                FrequencyPeak {
                    frame: 280,
                    magnitude: 19500,
                    refined_bin: 9000,
                },
            ],
        );
        let fp = Fingerprint {
            sample_rate_hz: SAMPLE_RATE_HZ,
            sample_count: 16000 * 4,
            peaks_by_band,
        };
        let bytes = fp.encode();
        assert!(bytes.len() > 48);
        assert_eq!(
            u32::from_le_bytes(bytes[0..4].try_into().unwrap()),
            HEADER_MAGIC
        );
        assert_eq!(
            u32::from_le_bytes(bytes[12..16].try_into().unwrap()),
            HEADER_SECOND_MAGIC
        );
        assert_eq!(
            u32::from_le_bytes(bytes[40..44].try_into().unwrap()),
            16000 * 4 + 3840
        );
        assert_eq!(
            u32::from_le_bytes(bytes[44..48].try_into().unwrap()),
            HEADER_FIXED_VALUE
        );
        assert_eq!(
            u32::from_le_bytes(bytes[48..52].try_into().unwrap()),
            BODY_MAGIC
        );
        let body_len = (bytes.len() - 48) as u32;
        assert_eq!(
            u32::from_le_bytes(bytes[8..12].try_into().unwrap()),
            body_len
        );
        assert_eq!(
            u32::from_le_bytes(bytes[52..56].try_into().unwrap()),
            body_len
        );
        assert_eq!(
            u32::from_le_bytes(bytes[4..8].try_into().unwrap()),
            crc32_ieee(&bytes[8..])
        );
        assert!(fp.to_data_uri().starts_with(DATA_URI_PREFIX));
    }

    #[test]
    fn fingerprint_extracts_peaks_from_synthetic_chord() {
        let n = (SAMPLE_RATE_HZ as usize) * 4;
        let mut pcm = Vec::with_capacity(n);
        for i in 0..n {
            let t = i as f64 / f64::from(SAMPLE_RATE_HZ);
            // Pulsed multi-tone signal so temporal peaks are pronounced across bands
            let env = 0.25 + 0.75 * (2.0 * PI * 1.8 * t).sin().powi(2);
            let s = env
                * (0.35 * (2.0 * PI * 440.0 * t).sin()
                    + 0.30 * (2.0 * PI * 1180.0 * t).sin()
                    + 0.25 * (2.0 * PI * 2450.0 * t).sin()
                    + 0.20 * (2.0 * PI * 4120.0 * t).sin());
            pcm.push((s * 16000.0).clamp(-32767.0, 32767.0) as i16);
        }
        let fp = fingerprint_pcm_16k(&pcm);
        assert!(fp.peak_count() > 0, "expected spectral peaks from synthetic chord");
        assert!(fp.peaks_by_band.len() >= 2, "expected peaks across multiple bands");
    }

    #[test]
    fn parse_recognition_response_extracts_track_metadata() {
        let json = r#"{
          "track": {
            "title": "Midnight Signal",
            "subtitle": "The Echoes",
            "url": "https://www.example.com/track/1",
            "genres": { "primary": "Electronic" },
            "images": { "coverarthq": "https://cdn.example.com/cover-hq.jpg" },
            "sections": [
              {
                "type": "SONG",
                "metadata": [
                  { "title": "Album", "text": "Horizon LP" },
                  { "title": "Released", "text": "2026" }
                ]
              }
            ]
          }
        }"#;
        let m = parse_recognition_response(json).expect("should parse track");
        assert_eq!(m.title, "Midnight Signal");
        assert_eq!(m.artist, "The Echoes");
        assert_eq!(m.album, "Horizon LP");
        assert_eq!(m.genre, "Electronic");
        assert_eq!(m.year, "2026");
        assert_eq!(m.cover_url, "https://cdn.example.com/cover-hq.jpg");
        assert_eq!(m.track_url, "https://www.example.com/track/1");
    }
}
