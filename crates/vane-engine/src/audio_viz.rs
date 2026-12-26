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

pub struct AudioSpectrumCapture {
    shared: Arc<Mutex<SpectrumSnapshot>>,
    stop: Arc<AtomicBool>,
}

impl AudioSpectrumCapture {
    pub fn start() -> Self {
        let shared = Arc::new(Mutex::new(SpectrumSnapshot::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let shared_bg = Arc::clone(&shared);
        let stop_bg = Arc::clone(&stop);

        thread::Builder::new()
            .name("vane-audio-viz".to_string())
            .spawn(move || {
                let _ = run_loopback_worker(shared_bg, stop_bg);
            })
            .ok();

        Self { shared, stop }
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

fn run_loopback_worker(shared: Arc<Mutex<SpectrumSnapshot>>, stop: Arc<AtomicBool>) -> Result<(), String> {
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
            device.build_input_stream(
                &config,
                move |data: &[f32], _| push_ring(&r, data, channels),
                err_fn,
                None,
            )
        }
        SampleFormat::I16 => {
            let r = Arc::clone(&ring);
            let mut tmp = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[i16], _| {
                    tmp.clear();
                    tmp.extend(data.iter().map(|&s| s as f32 / i16::MAX as f32));
                    push_ring(&r, &tmp, channels);
                },
                err_fn,
                None,
            )
        }
        SampleFormat::U16 => {
            let r = Arc::clone(&ring);
            let mut tmp = Vec::new();
            device.build_input_stream(
                &config,
                move |data: &[u16], _| {
                    tmp.clear();
                    tmp.extend(data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0));
                    push_ring(&r, &tmp, channels);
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

        if let Ok(guard) = ring.lock() {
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
}
