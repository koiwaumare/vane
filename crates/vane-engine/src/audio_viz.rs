//! Real-time 60 FPS Windows WASAPI loopback audio spectrum analyzer powered by `cpal` + `rustfft`.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use rustfft::{num_complex::Complex, FftPlanner};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

pub const NUM_VIZ_BANDS: usize = 32;
const FFT_SIZE: usize = 2048;

/// Normalized 32-band logarithmic spectrum snapshot (ISO 30 Hz .. 18 kHz).
#[derive(Debug, Clone, Copy)]
pub struct SpectrumSnapshot {
    pub bands: [f32; NUM_VIZ_BANDS],
    pub peaks: [f32; NUM_VIZ_BANDS],
    pub rms: f32,
    pub active: bool,
}

impl Default for SpectrumSnapshot {
    fn default() -> Self {
        Self {
            bands: [0.0; NUM_VIZ_BANDS],
            peaks: [0.0; NUM_VIZ_BANDS],
            rms: 0.0,
            active: false,
        }
    }
}

struct PcmTap {
    target_samples: usize,
    samples_16k: Vec<i16>,
    frac_pos: f64,
    last_sample: f32,
    peak_rms: f32,
    active: bool,
}

impl PcmTap {
    fn new(max_secs: f32) -> Self {
        let target_samples = ((max_secs.clamp(2.0, 20.0)) * 16_000.0) as usize;
        Self {
            target_samples,
            samples_16k: Vec::with_capacity(target_samples.min(160_000)),
            frac_pos: 0.0,
            last_sample: 0.0,
            peak_rms: 0.0,
            active: true,
        }
    }

    fn push_interleaved(&mut self, samples: &[f32], channels: usize, src_rate: f32) {
        if !self.active || channels == 0 || src_rate < 8_000.0 || self.samples_16k.len() >= self.target_samples {
            return;
        }
        let step = (src_rate as f64) / 16_000.0;
        let mut sum_sq = 0.0_f32;
        let mut mono_count = 0usize;
        for frame in samples.chunks(channels) {
            let mut sum = 0.0_f32;
            for &s in frame {
                sum += s;
            }
            let cur = sum / frame.len() as f32;
            sum_sq += cur * cur;
            mono_count += 1;

            while self.frac_pos < 1.0 && self.samples_16k.len() < self.target_samples {
                let interp = self.last_sample + (cur - self.last_sample) * self.frac_pos as f32;
                let s16 = (interp * 32_767.0).clamp(-32_767.0, 32_767.0) as i16;
                self.samples_16k.push(s16);
                self.frac_pos += step;
            }
            self.frac_pos -= 1.0;
            self.last_sample = cur;
        }
        if mono_count > 0 {
            let rms = (sum_sq / mono_count as f32).sqrt();
            if rms > self.peak_rms {
                self.peak_rms = rms;
            }
        }
    }
}

pub struct AudioSpectrumCapture {
    shared: Arc<Mutex<SpectrumSnapshot>>,
    external_ring: Arc<Mutex<(Vec<f32>, usize)>>,
    external_active_until: Arc<Mutex<Option<Instant>>>,
    pcm_tap: Arc<Mutex<Option<PcmTap>>>,
    stop: Arc<AtomicBool>,
}

impl AudioSpectrumCapture {
    pub fn start() -> Self {
        let shared = Arc::new(Mutex::new(SpectrumSnapshot::default()));
        let external_ring = Arc::new(Mutex::new((vec![0.0_f32; FFT_SIZE], 0usize)));
        let external_active_until = Arc::new(Mutex::new(None));
        let pcm_tap = Arc::new(Mutex::new(None));
        let stop = Arc::new(AtomicBool::new(false));
        let shared_bg = Arc::clone(&shared);
        let ext_ring_bg = Arc::clone(&external_ring);
        let ext_until_bg = Arc::clone(&external_active_until);
        let tap_bg = Arc::clone(&pcm_tap);
        let stop_bg = Arc::clone(&stop);

        thread::Builder::new()
            .name("vane-audio-viz".to_string())
            .spawn(move || {
                let _ = run_loopback_worker(shared_bg, ext_ring_bg, ext_until_bg, tap_bg, stop_bg);
            })
            .ok();

        Self {
            shared,
            external_ring,
            external_active_until,
            pcm_tap,
            stop,
        }
    }

    /// Starts buffering a 16 kHz mono PCM snapshot from live loopback audio for Vane Listen.
    pub fn begin_song_capture(&self, max_secs: f32) {
        if let Ok(mut guard) = self.pcm_tap.lock() {
            *guard = Some(PcmTap::new(max_secs));
        }
    }

    /// Returns the accumulated 16 kHz mono PCM samples and peak RMS seen so far.
    pub fn snapshot_song_pcm(&self) -> (Vec<i16>, f32) {
        if let Ok(guard) = self.pcm_tap.lock() {
            if let Some(ref tap) = *guard {
                return (tap.samples_16k.clone(), tap.peak_rms);
            }
        }
        (Vec::new(), 0.0)
    }

    /// Stops buffering and releases the live song-recognition PCM buffer.
    pub fn stop_song_capture(&self) {
        if let Ok(mut guard) = self.pcm_tap.lock() {
            *guard = None;
        }
    }

    /// Feeds interleaved stereo PCM directly from `vEngine` (`CefAudioHandler`)
    /// so the 32-band FFT responds immediately with zero loopback latency.
    pub fn push_external_pcm(&self, interleaved_stereo: &[f32], sample_rate: f32) {
        if interleaved_stereo.is_empty() {
            return;
        }
        push_ring(&self.external_ring, interleaved_stereo, 2);
        if let Ok(mut guard) = self.pcm_tap.lock() {
            if let Some(ref mut tap) = *guard {
                tap.push_interleaved(interleaved_stereo, 2, sample_rate);
            }
        }
        if let Ok(mut until) = self.external_active_until.lock() {
            *until = Some(Instant::now() + Duration::from_millis(350));
        }
    }

    pub fn snapshot(&self) -> SpectrumSnapshot {
        self.shared.lock().map(|g| *g).unwrap_or_default()
    }
}

impl Drop for AudioSpectrumCapture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

fn push_ring(ring: &Mutex<(Vec<f32>, usize)>, samples: &[f32], channels: usize) {
    if channels == 0 {
        return;
    }
    if let Ok(mut guard) = ring.lock() {
        let (ref mut buf, ref mut pos) = *guard;
        let len = buf.len();
        for frame in samples.chunks(channels) {
            let mut sum = 0.0_f32;
            for &s in frame {
                sum += s;
            }
            buf[*pos] = sum / frame.len() as f32;
            *pos = (*pos + 1) % len;
        }
    }
}

fn run_loopback_worker(
    shared: Arc<Mutex<SpectrumSnapshot>>,
    external_ring: Arc<Mutex<(Vec<f32>, usize)>>,
    external_active_until: Arc<Mutex<Option<Instant>>>,
    pcm_tap: Arc<Mutex<Option<PcmTap>>>,
    stop: Arc<AtomicBool>,
) -> Result<(), String> {
    let host = cpal::default_host();
    let Some(device) = host.default_output_device() else {
        return Err("No default audio output device".to_string());
    };
    let supported = device
        .default_output_config()
        .map_err(|e| format!("Failed to read output config: {e}"))?;
    let sample_format = supported.sample_format();
    let sample_rate = supported.sample_rate().0 as f32;
    let channels = supported.channels() as usize;
    let config: StreamConfig = supported.into();

    let ring = Arc::new(Mutex::new((vec![0.0_f32; FFT_SIZE], 0usize)));
    let err_fn = |_err| {};

    let stream = match sample_format {
        SampleFormat::F32 => {
            let r = Arc::clone(&ring);
            let t = Arc::clone(&pcm_tap);
            let eu = Arc::clone(&external_active_until);
            device.build_input_stream(
                &config,
                move |data: &[f32], _| {
                    push_ring(&r, data, channels);
                    let ext_active = eu.lock().ok().and_then(|g| *g).is_some_and(|ts| Instant::now() < ts);
                    if !ext_active {
                        if let Ok(mut guard) = t.lock() {
                            if let Some(ref mut tap) = *guard {
                                tap.push_interleaved(data, channels, sample_rate);
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::I16 => {
            let r = Arc::clone(&ring);
            let t = Arc::clone(&pcm_tap);
            let eu = Arc::clone(&external_active_until);
            let mut tmp = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    tmp.clear();
                    tmp.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    push_ring(&r, &tmp, channels);
                    let ext_active = eu.lock().ok().and_then(|g| *g).is_some_and(|ts| Instant::now() < ts);
                    if !ext_active {
                        if let Ok(mut guard) = t.lock() {
                            if let Some(ref mut tap) = *guard {
                                tap.push_interleaved(&tmp, channels, sample_rate);
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let r = Arc::clone(&ring);
            let t = Arc::clone(&pcm_tap);
            let eu = Arc::clone(&external_active_until);
            let mut tmp = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    tmp.clear();
                    tmp.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    push_ring(&r, &tmp, channels);
                    let ext_active = eu.lock().ok().and_then(|g| *g).is_some_and(|ts| Instant::now() < ts);
                    if !ext_active {
                        if let Ok(mut guard) = t.lock() {
                            if let Some(ref mut tap) = *guard {
                                tap.push_interleaved(&tmp, channels, sample_rate);
                            }
                        }
                    }
                },
                err_fn,
                None,
            )
        }
        _ => return Err("Unsupported audio sample format".to_string()),
    }
    .map_err(|e| format!("Failed to open WASAPI loopback stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start loopback stream: {e}"))?;

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_SIZE);
    let hann: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
        .collect();
    let mut fft_buf = vec![Complex::new(0.0_f32, 0.0_f32); FFT_SIZE];
    let mut mags = vec![0.0_f32; FFT_SIZE / 2];

    let mut smooth = [0.0_f32; NUM_VIZ_BANDS];
    let mut peaks = [0.0_f32; NUM_VIZ_BANDS];
    let mut peak_vel = [0.0_f32; NUM_VIZ_BANDS];
    let mut ordered = vec![0.0_f32; FFT_SIZE];
    let mut last_tick = Instant::now();

    while !stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(15));
        let dt = last_tick.elapsed().as_secs_f32().clamp(0.004, 0.05);
        last_tick = Instant::now();

        let use_external = external_active_until
            .lock()
            .ok()
            .and_then(|g| *g)
            .is_some_and(|t| Instant::now() < t);
        let src_ring = if use_external { &external_ring } else { &ring };
        if let Ok(guard) = src_ring.lock() {
            let (ref buf, pos) = *guard;
            let tail = FFT_SIZE - pos;
            ordered[..tail].copy_from_slice(&buf[pos..]);
            ordered[tail..].copy_from_slice(&buf[..pos]);
        } else {
            continue;
        }

        let rms = compute_fft_bands(&ordered, sample_rate, &hann, fft.as_ref(), &mut fft_buf, &mut mags);
        let raw_bands = map_bins_to_iso_bands(&mags, sample_rate);
        let active = rms > 0.0018;

        for i in 0..NUM_VIZ_BANDS {
            let target = raw_bands[i];
            let cur = smooth[i];
            // Fast organic attack, smooth logarithmic release
            smooth[i] = if target >= cur {
                cur + (target - cur) * 0.55
            } else {
                (cur - (cur - target) * (1.0 - (-dt * 10.5).exp())).max(0.0)
            };
            // Independent ballistic peak-hold with gravity acceleration
            if smooth[i] >= peaks[i] {
                peaks[i] = smooth[i];
                peak_vel[i] = 0.0;
            } else {
                peak_vel[i] += dt * 1.45;
                peaks[i] = (peaks[i] - peak_vel[i] * dt).max(smooth[i]);
            }
        }

        if let Ok(mut out) = shared.lock() {
            out.bands = smooth;
            out.peaks = peaks;
            out.rms = rms;
            out.active = active;
        }
    }
    Ok(())
}

fn compute_fft_bands(
    ordered: &[f32],
    _sample_rate: f32,
    hann: &[f32],
    fft: &dyn rustfft::Fft<f32>,
    fft_buf: &mut [Complex<f32>],
    mags: &mut [f32],
) -> f32 {
    let mut sum_sq = 0.0_f32;
    let norm = 2.0 / FFT_SIZE as f32;
    for i in 0..FFT_SIZE {
        let s = ordered[i];
        sum_sq += s * s;
        fft_buf[i] = Complex::new(s * hann[i], 0.0);
    }
    fft.process(fft_buf);
    for k in 0..(FFT_SIZE / 2) {
        mags[k] = fft_buf[k].norm() * norm;
    }
    (sum_sq / FFT_SIZE as f32).sqrt()
}

fn map_bins_to_iso_bands(mags: &[f32], sample_rate: f32) -> [f32; NUM_VIZ_BANDS] {
    let f_min = 30.0_f32;
    let f_max = (sample_rate * 0.45).min(18_000.0);
    let bin_hz = sample_rate / FFT_SIZE as f32;
    let max_bin = mags.len().saturating_sub(1);
    let mut bands = [0.0_f32; NUM_VIZ_BANDS];

    for i in 0..NUM_VIZ_BANDS {
        let t0 = i as f32 / NUM_VIZ_BANDS as f32;
        let t1 = (i + 1) as f32 / NUM_VIZ_BANDS as f32;
        let lo_hz = f_min * (f_max / f_min).powf(t0);
        let hi_hz = f_min * (f_max / f_min).powf(t1);
        let center_hz = (lo_hz * hi_hz).sqrt();

        let b0 = (lo_hz / bin_hz).floor() as usize;
        let b1 = (hi_hz / bin_hz).ceil() as usize;
        let mut peak = 0.0_f32;
        let mut sum = 0.0_f32;
        let mut cnt = 0usize;
        for b in b0.clamp(1, max_bin)..=b1.clamp(b0.clamp(1, max_bin), max_bin) {
            let v = mags[b];
            if v > peak {
                peak = v;
            }
            sum += v;
            cnt += 1;
        }
        let val = if cnt > 0 { peak * 0.65 + (sum / cnt as f32) * 0.35 } else { 0.0 };
        // +3.2 dB/octave pink-noise tilt so treble stays naturally balanced with bass
        let octaves_above_1k = (center_hz / 1000.0).max(0.03).log2();
        let db = 20.0 * val.max(1e-6).log10() + octaves_above_1k * 3.2;
        // Studio meter range: -58 dB .. -2 dB
        bands[i] = ((db + 58.0) / 56.0).clamp(0.0, 1.0);
    }
    bands
}

// -----------------------------------------------------------------------------
// Real-time Rust DSP Output Engine for `vAudio` (`CefAudioHandler` -> WASAPI)
// -----------------------------------------------------------------------------

const EQ_FREQS_HZ: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];
const MAX_ITD_SAMPLES: usize = 64; // covers up to ~1.3 ms at 48 kHz

/// Live DSP parameter snapshot synchronized from `VaneApp` / Vane Acoustics UI.
#[derive(Debug, Clone, PartialEq)]
pub struct VaneAudioDspConfig {
    pub enabled: bool,
    pub boost_pct: u16,
    pub eq_bands: [f32; 10],
    pub spatial_width: u16,
    pub ambience: u16,
    pub stage_depth: u16,
    pub tweeter_air: i8,
    pub sub_bass: i8,
    pub lr_balance: i8,
    pub headphone_mode: bool,
}

impl Default for VaneAudioDspConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            boost_pct: 100,
            eq_bands: [0.0; 10],
            spatial_width: 100,
            ambience: 0,
            stage_depth: 55,
            tweeter_air: 0,
            sub_bass: 0,
            lr_balance: 0,
            headphone_mode: true,
        }
    }
}

impl VaneAudioDspConfig {
    pub fn is_effectively_flat(&self) -> bool {
        if !self.enabled {
            return true;
        }
        self.boost_pct == 100
            && self.spatial_width == 100
            && self.ambience == 0
            && self.tweeter_air == 0
            && self.sub_bass == 0
            && self.lr_balance == 0
            && self.eq_bands.iter().all(|g| g.abs() < 0.05)
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1_l: f32,
    z2_l: f32,
    z1_r: f32,
    z2_r: f32,
}

impl Biquad {
    fn identity() -> Self {
        Self {
            b0: 1.0,
            ..Default::default()
        }
    }

    fn peaking(sr: f32, freq: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.02 || freq >= sr * 0.45 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sr;
        let alpha = w0.sin() / (2.0 * q.max(0.2));
        let cos_w0 = w0.cos();
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            ..Default::default()
        }
    }

    fn low_shelf(sr: f32, freq: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.02 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            ..Default::default()
        }
    }

    fn high_shelf(sr: f32, freq: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.02 || freq >= sr * 0.46 {
            return Self::identity();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sr;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 * 0.5 * std::f32::consts::SQRT_2;
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
            ..Default::default()
        }
    }

    fn copy_coeffs_from(&mut self, other: &Self) {
        self.b0 = other.b0;
        self.b1 = other.b1;
        self.b2 = other.b2;
        self.a1 = other.a1;
        self.a2 = other.a2;
    }

    #[inline]
    fn process_stereo(&mut self, l: f32, r: f32) -> (f32, f32) {
        let out_l = self.b0 * l + self.z1_l;
        self.z1_l = self.b1 * l - self.a1 * out_l + self.z2_l;
        self.z2_l = self.b2 * l - self.a2 * out_l;

        let out_r = self.b0 * r + self.z1_r;
        self.z1_r = self.b1 * r - self.a1 * out_r + self.z2_r;
        self.z2_r = self.b2 * r - self.a2 * out_r;
        (out_l, out_r)
    }
}

/// Real-time stereo DSP chain implementing Vane Acoustics 10-band EQ, preamp boost,
/// sub/tweeter shelves, mid/side stereo width, 380 µs binaural ITD crossfeed, and soft limiter.
pub struct VaneAudioDspProcessor {
    sample_rate: f32,
    eq: [Biquad; 10],
    sub_shelf: Biquad,
    air_shelf: Biquad,
    itd_l: [f32; MAX_ITD_SAMPLES],
    itd_r: [f32; MAX_ITD_SAMPLES],
    itd_pos: usize,
    last_cfg: VaneAudioDspConfig,
}

impl VaneAudioDspProcessor {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate.max(8_000.0);
        let cfg = VaneAudioDspConfig::default();
        let mut p = Self {
            sample_rate: sr,
            eq: [Biquad::identity(); 10],
            sub_shelf: Biquad::identity(),
            air_shelf: Biquad::identity(),
            itd_l: [0.0; MAX_ITD_SAMPLES],
            itd_r: [0.0; MAX_ITD_SAMPLES],
            itd_pos: 0,
            last_cfg: cfg.clone(),
        };
        p.recompute_filters(&cfg);
        p
    }

    fn recompute_filters(&mut self, cfg: &VaneAudioDspConfig) {
        for i in 0..10 {
            let gain = cfg.eq_bands[i].clamp(-12.0, 12.0);
            let next = Biquad::peaking(self.sample_rate, EQ_FREQS_HZ[i], 1.25, gain);
            self.eq[i].copy_coeffs_from(&next);
        }
        let sub_next = Biquad::low_shelf(self.sample_rate, 115.0, cfg.sub_bass.clamp(-12, 12) as f32);
        self.sub_shelf.copy_coeffs_from(&sub_next);
        let air_next =
            Biquad::high_shelf(self.sample_rate, 7500.0, cfg.tweeter_air.clamp(-12, 12) as f32);
        self.air_shelf.copy_coeffs_from(&air_next);
        self.last_cfg = cfg.clone();
    }

    pub fn process_stereo_in_place(&mut self, interleaved_stereo: &mut [f32], cfg: &VaneAudioDspConfig) {
        if !cfg.enabled {
            return;
        }
        if *cfg != self.last_cfg {
            self.recompute_filters(cfg);
        }
        let boost = (cfg.boost_pct.clamp(25, 300) as f32) / 100.0;
        let width = (cfg.spatial_width.clamp(0, 220) as f32) / 100.0;
        let ambience = (cfg.ambience.clamp(0, 100) as f32) / 100.0;
        let depth = (cfg.stage_depth.clamp(0, 100) as f32) / 100.0;
        let bal = (cfg.lr_balance.clamp(-100, 100) as f32) / 100.0;
        let gain_l = if bal > 0.0 { 1.0 - bal * 0.85 } else { 1.0 };
        let gain_r = if bal < 0.0 { 1.0 + bal * 0.85 } else { 1.0 };
        // ~380 µs binaural ITD delay scaled cleanly to active sample rate
        let itd_delay = ((self.sample_rate * 0.00038).round() as usize).clamp(1, MAX_ITD_SAMPLES - 1);
        let crossfeed = if cfg.headphone_mode {
            (0.08 + ambience * 0.14) * (0.4 + depth * 0.6)
        } else {
            ambience * 0.08
        };

        for frame in interleaved_stereo.chunks_exact_mut(2) {
            let mut l = frame[0] * boost;
            let mut r = frame[1] * boost;
            if !l.is_finite() {
                l = 0.0;
            }
            if !r.is_finite() {
                r = 0.0;
            }
            for bq in &mut self.eq {
                (l, r) = bq.process_stereo(l, r);
            }
            (l, r) = self.sub_shelf.process_stereo(l, r);
            (l, r) = self.air_shelf.process_stereo(l, r);

            // Mid/Side stereo width shaping
            let mid = 0.5 * (l + r);
            let side = 0.5 * (l - r) * width;
            l = mid + side;
            r = mid - side;

            // Binaural ITD crossfeed + gentle ambience halo
            self.itd_l[self.itd_pos] = l;
            self.itd_r[self.itd_pos] = r;
            let read_idx = (self.itd_pos + MAX_ITD_SAMPLES - itd_delay) % MAX_ITD_SAMPLES;
            let dl = self.itd_l[read_idx];
            let dr = self.itd_r[read_idx];
            self.itd_pos = (self.itd_pos + 1) % MAX_ITD_SAMPLES;
            if crossfeed > 0.001 {
                l = l * (1.0 - crossfeed * 0.35) + dr * crossfeed;
                r = r * (1.0 - crossfeed * 0.35) + dl * crossfeed;
            }

            // Smooth soft-knee tanh limiter prevents digital clipping up to 300% boost
            frame[0] = (l * gain_l).tanh().clamp(-0.99, 0.99);
            frame[1] = (r * gain_r).tanh().clamp(-0.99, 0.99);
        }
    }
}

/// Shared lock-safe ring buffer for streaming CEF PCM through `VaneAudioDspProcessor` to WASAPI.
struct PcmRing {
    buf: Vec<f32>,
    read_pos: usize,
    write_pos: usize,
    len: usize,
}

impl PcmRing {
    fn new(capacity_samples: usize) -> Self {
        Self {
            buf: vec![0.0_f32; capacity_samples.max(4096)],
            read_pos: 0,
            write_pos: 0,
            len: 0,
        }
    }

    fn push_slice(&mut self, data: &[f32]) {
        let cap = self.buf.len();
        for &s in data {
            if self.len == cap {
                self.read_pos = (self.read_pos + 1) % cap;
                self.len -= 1;
            }
            self.buf[self.write_pos] = s;
            self.write_pos = (self.write_pos + 1) % cap;
            self.len += 1;
        }
    }

    fn pop_stereo(&mut self) -> (f32, f32) {
        if self.len < 2 {
            return (0.0, 0.0);
        }
        let cap = self.buf.len();
        let l = self.buf[self.read_pos];
        self.read_pos = (self.read_pos + 1) % cap;
        let r = self.buf[self.read_pos];
        self.read_pos = (self.read_pos + 1) % cap;
        self.len -= 2;
        (l, r)
    }
}

/// Dedicated `cpal` WASAPI output engine fed directly by `vEngine` (`CefAudioHandler`).
pub struct VaneAudioDspOutput {
    ring: Arc<Mutex<PcmRing>>,
    sample_rate: u32,
    _stream: cpal::Stream,
    alive: Arc<AtomicBool>,
}

// `cpal::Stream` is held alive for the lifetime of `VaneAudioDspOutput` and only dropped on exit.
unsafe impl Send for VaneAudioDspOutput {}
unsafe impl Sync for VaneAudioDspOutput {}

impl VaneAudioDspOutput {
    pub fn try_open() -> Option<Self> {
        let host = cpal::default_host();
        let device = host.default_output_device()?;
        let supported = device.default_output_config().ok()?;
        let sample_format = supported.sample_format();
        let sample_rate = supported.sample_rate().0;
        let channels = supported.channels() as usize;
        let config: StreamConfig = supported.into();
        let ring = Arc::new(Mutex::new(PcmRing::new(sample_rate as usize * 2))); // ~1s stereo safety ring
        let alive = Arc::new(AtomicBool::new(true));
        let alive_err = Arc::clone(&alive);
        let err_fn = move |_err| {
            alive_err.store(false, Ordering::Relaxed);
        };

        let stream = match sample_format {
            SampleFormat::F32 => {
                let r = Arc::clone(&ring);
                device.build_output_stream(
                    &config,
                    move |out: &mut [f32], _| {
                        if let Ok(mut g) = r.lock() {
                            for frame in out.chunks_mut(channels.max(1)) {
                                let (l, ri) = g.pop_stereo();
                                if frame.len() >= 2 {
                                    frame[0] = l;
                                    frame[1] = ri;
                                    for ch in &mut frame[2..] {
                                        *ch = 0.5 * (l + ri);
                                    }
                                } else if !frame.is_empty() {
                                    frame[0] = 0.5 * (l + ri);
                                }
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            SampleFormat::I16 => {
                let r = Arc::clone(&ring);
                device.build_output_stream(
                    &config,
                    move |out: &mut [i16], _| {
                        if let Ok(mut g) = r.lock() {
                            for frame in out.chunks_mut(channels.max(1)) {
                                let (l, ri) = g.pop_stereo();
                                let il = (l.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                                let ir = (ri.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
                                if frame.len() >= 2 {
                                    frame[0] = il;
                                    frame[1] = ir;
                                    let mid = ((il as i32 + ir as i32) / 2) as i16;
                                    for ch in &mut frame[2..] {
                                        *ch = mid;
                                    }
                                } else if !frame.is_empty() {
                                    frame[0] = ((il as i32 + ir as i32) / 2) as i16;
                                }
                            }
                        }
                    },
                    err_fn,
                    None,
                )
            }
            _ => return None,
        }
        .ok()?;
        stream.play().ok()?;

        Some(Self {
            ring,
            sample_rate,
            _stream: stream,
            alive,
        })
    }

    pub fn sample_rate(&self) -> u32 {
        self.sample_rate
    }

    pub fn is_active(&self) -> bool {
        self.alive.load(Ordering::Relaxed)
    }

    pub fn push_stereo(&self, interleaved_stereo: &[f32]) {
        if interleaved_stereo.is_empty() {
            return;
        }
        if let Ok(mut g) = self.ring.lock() {
            g.push_slice(interleaved_stereo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hann_fft_detects_1khz_sine_peak() {
        let sr = 48_000.0_f32;
        let samples: Vec<f32> = (0..FFT_SIZE)
            .map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / sr).sin() * 0.6)
            .collect();
        let hann: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos()))
            .collect();
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let mut fft_buf = vec![Complex::new(0.0_f32, 0.0_f32); FFT_SIZE];
        let mut mags = vec![0.0_f32; FFT_SIZE / 2];
        let rms = compute_fft_bands(&samples, sr, &hann, fft.as_ref(), &mut fft_buf, &mut mags);
        let bands = map_bins_to_iso_bands(&mags, sr);
        assert!(rms > 0.35);
        let (max_idx, &max_val) = bands
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .unwrap();
        // 1 kHz sits in the mid-band (around index 15..20 on a 30 Hz..18 kHz log scale)
        assert!(max_val > 0.75);
        assert!((14..=21).contains(&max_idx), "expected 1kHz near mid band, got {max_idx}");
    }

    #[test]
    fn dsp_processor_handles_presets_without_nan_or_clipping() {
        let sr = 48_000.0_f32;
        let mut proc = VaneAudioDspProcessor::new(sr);
        let presets = [
            VaneAudioDspConfig::default(),
            VaneAudioDspConfig {
                enabled: true,
                boost_pct: 150,
                eq_bands: [3.0, 2.5, 1.0, 0.0, 1.5, 2.5, 3.0, 2.5, 2.0, 1.5],
                spatial_width: 145,
                ambience: 35,
                stage_depth: 70,
                tweeter_air: 3,
                sub_bass: 4,
                lr_balance: 0,
                headphone_mode: true,
            },
            VaneAudioDspConfig {
                enabled: true,
                boost_pct: 300,
                eq_bands: [10.0, 9.0, 6.0, 2.0, 0.0, -1.0, 1.0, 2.0, 3.0, 2.0],
                spatial_width: 180,
                ambience: 60,
                stage_depth: 85,
                tweeter_air: 6,
                sub_bass: 8,
                lr_balance: -15,
                headphone_mode: true,
            },
        ];
        for cfg in &presets {
            let mut buf: Vec<f32> = (0..512)
                .flat_map(|i| {
                    let s = (2.0 * std::f32::consts::PI * 220.0 * i as f32 / sr).sin() * 0.7;
                    [s, -s * 0.9]
                })
                .collect();
            proc.process_stereo_in_place(&mut buf, cfg);
            for &sample in &buf {
                assert!(sample.is_finite(), "DSP produced non-finite sample");
                assert!(sample.abs() <= 1.0, "DSP clipped past 1.0: {sample}");
            }
        }
    }

    #[test]
    fn external_pcm_feed_populates_ring_and_flat_check() {
        let cfg = VaneAudioDspConfig::default();
        assert!(cfg.is_effectively_flat());
        let active_cfg = VaneAudioDspConfig {
            enabled: true,
            boost_pct: 120,
            ..Default::default()
        };
        assert!(!active_cfg.is_effectively_flat());
        let mut ring = PcmRing::new(16);
        ring.push_slice(&[0.25, -0.25, 0.5, -0.5]);
        assert_eq!(ring.pop_stereo(), (0.25, -0.25));
        assert_eq!(ring.pop_stereo(), (0.5, -0.5));
        assert_eq!(ring.pop_stereo(), (0.0, 0.0));
    }
}
