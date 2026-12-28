//! Hears what the host plays, for the waves. Windows hands out the sound of one
//! program and those it started; nothing else is heard, and nothing is kept.

#[cfg(any(windows, test))]
use std::f32::consts::TAU;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::{
    mem::ManuallyDrop,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{Sender, channel},
    },
};

#[cfg(windows)]
use windows::{
    Win32::{
        Foundation::{CloseHandle, WAIT_OBJECT_0},
        Media::Audio::*,
        System::{
            Com::{
                BLOB, COINIT_MULTITHREADED, CoInitializeEx,
                StructuredStorage::{
                    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
                },
            },
            Threading::{CreateEventW, WaitForSingleObject},
            Variant::VT_BLOB,
        },
    },
    core::{Interface, Ref, Result, implement},
};

#[cfg(any(windows, test))]
const RATE: u32 = 48_000;
/// Samples looked at together; a power of two.
#[cfg(any(windows, test))]
const WINDOW: usize = 2048;
/// Frequency bands of a [`Spectrum`].
pub const BANDS: usize = 48;

#[cfg(windows)]
struct Heard {
    /// The latest samples, oldest at `next`.
    samples: [f32; WINDOW],
    next: usize,
    at: Instant,
}

/// Listens until it is dropped. If Windows refuses, there is only silence.
#[cfg(windows)]
pub struct Listener {
    heard: Arc<Mutex<Heard>>,
    stop: Arc<AtomicBool>,
}

#[cfg(windows)]
impl Listener {
    pub fn start(process: u32) -> Self {
        let heard = Arc::new(Mutex::new(Heard {
            samples: [0.0; WINDOW],
            next: 0,
            at: Instant::now(),
        }));
        let stop = Arc::new(AtomicBool::new(false));
        std::thread::spawn({
            let (heard, stop) = (heard.clone(), stop.clone());
            move || {
                let _ = listen(process, &heard, &stop);
            }
        });
        Self { heard, stop }
    }

    /// The latest samples in order. Silence when nothing arrived for a while.
    fn samples(&self) -> [f32; WINDOW] {
        let mut out = [0.0; WINDOW];
        if let Ok(heard) = self.heard.lock()
            && heard.at.elapsed() < Duration::from_millis(150)
        {
            let (new, old) = heard.samples.split_at(heard.next);
            out[..old.len()].copy_from_slice(old);
            out[old.len()..].copy_from_slice(new);
        }
        out
    }
}

#[cfg(windows)]
impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Activated(Sender<()>);

#[cfg(windows)]
impl IActivateAudioInterfaceCompletionHandler_Impl for Activated_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

#[cfg(windows)]
fn open(process: u32) -> Result<IAudioClient> {
    let mut parameters = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: process,
                ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
            },
        },
    };
    // Points to our own memory, which must not be freed with it.
    let wrapped = ManuallyDrop::new(PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                wReserved1: 0,
                wReserved2: 0,
                wReserved3: 0,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB {
                        cbSize: size_of_val(&parameters) as u32,
                        pBlobData: (&raw mut parameters).cast(),
                    },
                },
            }),
        },
    });
    let (tx, rx) = channel();
    let handler: IActivateAudioInterfaceCompletionHandler = Activated(tx).into();
    unsafe {
        let operation = ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&*wrapped),
            &handler,
        )?;
        let _ = rx.recv();
        let (mut status, mut client) = (Default::default(), None);
        operation.GetActivateResult(&mut status, &mut client)?;
        status.ok()?;
        client.ok_or_else(windows::core::Error::empty)?.cast()
    }
}

#[cfg(windows)]
fn listen(process: u32, heard: &Mutex<Heard>, stop: &AtomicBool) -> Result<()> {
    const CHANNELS: u16 = 2;
    const FRAME: u16 = CHANNELS * 4;
    let format = WAVEFORMATEX {
        wFormatTag: 3, // WAVE_FORMAT_IEEE_FLOAT
        nChannels: CHANNELS,
        nSamplesPerSec: RATE,
        nAvgBytesPerSec: RATE * FRAME as u32,
        nBlockAlign: FRAME,
        wBitsPerSample: 32,
        cbSize: 0,
    };
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let client = open(process)?;
        client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
            0,
            0,
            &format,
            None,
        )?;
        let arrived = CreateEventW(None, false, false, None)?;
        let result = (|| {
            client.SetEventHandle(arrived)?;
            let capture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            while !stop.load(Ordering::Relaxed) {
                if WaitForSingleObject(arrived, 200) == WAIT_OBJECT_0 {
                    drain(&capture, heard)?;
                }
            }
            client.Stop()
        })();
        let _ = CloseHandle(arrived);
        result
    }
}

#[cfg(windows)]
unsafe fn drain(capture: &IAudioCaptureClient, heard: &Mutex<Heard>) -> Result<()> {
    unsafe {
        while capture.GetNextPacketSize()? > 0 {
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
            capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None)?;
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
            if !silent
                && !data.is_null()
                && let Ok(mut heard) = heard.lock()
            {
                let sound = std::slice::from_raw_parts(data.cast::<[f32; 2]>(), frames as usize);
                for [left, right] in sound {
                    let next = heard.next;
                    heard.samples[next] = (left + right) / 2.0;
                    heard.next = (next + 1) % WINDOW;
                }
                heard.at = Instant::now();
            }
            capture.ReleaseBuffer(frames)?;
        }
    }
    Ok(())
}

// QtWebEngine measures this page's Web Audio output only. No access to the
// microphone or the desktop mix is necessary.
#[cfg(target_os = "linux")]
pub struct Listener;

#[cfg(target_os = "linux")]
thread_local! {
    static LATEST: std::cell::Cell<Option<(Instant, [f32; BANDS])>> = const { std::cell::Cell::new(None) };
}

#[cfg(target_os = "linux")]
impl Listener {
    pub fn start(_: u32) -> Self {
        Self
    }

    pub fn receive(bands: Vec<f32>) {
        if let Ok(levels) = bands.try_into() {
            LATEST.set(Some((Instant::now(), levels)));
        }
    }

    fn levels(&self) -> [f32; BANDS] {
        LATEST
            .get()
            .filter(|(at, _)| at.elapsed() < Duration::from_millis(250))
            .map_or([f32::NEG_INFINITY; BANDS], |(_, bands)| bands)
    }
}

/// How strong each band is right now, from 0 to 1, moving smoothly.
pub struct Spectrum {
    pub bands: [f32; BANDS],
    /// The loudest lately in dB. Bands are measured against it, so that a low
    /// volume still moves the waves.
    peak: f32,
}

/// What is shown between silence and the loudest, in dB.
const RANGE: f32 = 42.0;
/// Below this is noise, which should not be blown up.
const QUIET: f32 = -75.0;

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            bands: [0.0; BANDS],
            peak: QUIET,
        }
    }
}

impl Spectrum {
    /// Moves on by `seconds`. `smooth` from 0 (nervous) to 1 (slow). Without a
    /// listener the bands sink to rest.
    pub fn update(&mut self, listener: Option<&Listener>, seconds: f32, smooth: f32) {
        let found = match listener {
            #[cfg(windows)]
            Some(listener) => levels(&listener.samples()),
            #[cfg(target_os = "linux")]
            Some(listener) => listener.levels(),
            None => [f32::NEG_INFINITY; BANDS],
        };
        self.follow(&found, seconds, smooth);
    }

    fn follow(&mut self, found: &[f32; BANDS], seconds: f32, smooth: f32) {
        let loudest = found.iter().copied().fold(QUIET, f32::max);
        self.peak = loudest.max(self.peak - 4.0 * seconds);
        // Rises faster than it falls.
        let share = |time: f32| 1.0 - (-seconds / time).exp();
        let (up, down) = (share(0.02 + 0.10 * smooth), share(0.08 + 0.45 * smooth));
        for (band, level) in self.bands.iter_mut().zip(found) {
            let wanted = if *level <= QUIET {
                0.0
            } else {
                (1.0 + (level - self.peak) / RANGE).clamp(0.0, 1.0)
            };
            *band += (wanted - *band) * if wanted > *band { up } else { down };
        }
    }

    pub fn at_rest(&self) -> bool {
        self.bands.iter().all(|b| *b < 0.004)
    }
}

/// Middle of a band in Hz; evenly spaced to the ear.
#[cfg(any(windows, test))]
fn center(band: f32) -> f32 {
    const LOW: f32 = 45.0;
    const HIGH: f32 = 13_000.0;
    LOW * (HIGH / LOW).powf(band / (BANDS - 1) as f32)
}

/// Strength of each band in dB. Higher ones are lifted, as music has less there.
#[cfg(any(windows, test))]
fn levels(samples: &[f32; WINDOW]) -> [f32; BANDS] {
    let mut re = [0.0; WINDOW];
    let mut im = [0.0; WINDOW];
    for (i, (out, sample)) in re.iter_mut().zip(samples).enumerate() {
        let window = 0.5 - 0.5 * (TAU * i as f32 / WINDOW as f32).cos();
        *out = sample * window;
    }
    transform(&mut re, &mut im);
    let power = |bin: usize| {
        let bin = bin.clamp(1, WINDOW / 2 - 1);
        (re[bin] * re[bin] + im[bin] * im[bin]) / (WINDOW as f32 / 4.0).powi(2)
    };
    std::array::from_fn(|band| {
        let bin = |b: f32| center(b) * WINDOW as f32 / RATE as f32;
        let (from, to) = (bin(band as f32 - 0.5), bin(band as f32 + 0.5));
        let strongest = if to - from < 1.5 {
            // Low bands are narrower than what can be told apart.
            let middle = bin(band as f32);
            let (low, share) = (middle.floor(), middle.fract());
            power(low as usize) * (1.0 - share) + power(low as usize + 1) * share
        } else {
            (from.round() as usize..=to.round() as usize)
                .map(power)
                .fold(0.0, f32::max)
        };
        let lift = 3.0 * (center(band as f32) / 200.0).log2().max(0.0);
        10.0 * (strongest + 1e-12).log10() + lift
    })
}

/// Fast Fourier transform in place.
#[cfg(any(windows, test))]
fn transform(re: &mut [f32; WINDOW], im: &mut [f32; WINDOW]) {
    let bits = WINDOW.trailing_zeros();
    for i in 0..WINDOW {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut size = 2;
    while size <= WINDOW {
        let half = size / 2;
        for k in 0..half {
            let (sin, cos) = (-TAU * k as f32 / size as f32).sin_cos();
            for a in (k..WINDOW).step_by(size) {
                let b = a + half;
                let r = re[b] * cos - im[b] * sin;
                let i = re[b] * sin + im[b] * cos;
                (re[b], im[b]) = (re[a] - r, im[a] - i);
                re[a] += r;
                im[a] += i;
            }
        }
        size *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, loudness: f32) -> [f32; WINDOW] {
        std::array::from_fn(|i| (TAU * hz * i as f32 / RATE as f32).sin() * loudness)
    }

    #[test]
    fn a_tone_is_strongest_in_its_own_band() {
        for band in [4, 12, 24, 36, 46] {
            let found = levels(&tone(center(band as f32), 0.5));
            let best = (0..BANDS)
                .max_by(|a, b| found[*a].total_cmp(&found[*b]))
                .unwrap();
            assert!(best.abs_diff(band) <= 1, "{band} found as {best}");
        }
    }

    #[test]
    fn quiet_music_moves_as_much_as_loud_music() {
        let shown = |loudness| {
            let mut spectrum = Spectrum::default();
            for _ in 0..60 {
                spectrum.follow(&levels(&tone(440.0, loudness)), 0.033, 0.3);
            }
            spectrum.bands.iter().copied().fold(0.0, f32::max)
        };
        assert!(shown(0.8) > 0.95);
        assert!(shown(0.02) > 0.95);
    }

    #[test]
    fn silence_comes_to_rest() {
        let mut spectrum = Spectrum::default();
        spectrum.follow(&levels(&tone(440.0, 0.5)), 0.1, 0.0);
        assert!(!spectrum.at_rest());
        for _ in 0..200 {
            spectrum.follow(&levels(&[0.0; WINDOW]), 0.033, 1.0);
        }
        assert!(spectrum.at_rest());
    }

    /// Shows what a running program plays: set `YTMR_LISTEN_TO` to its number and
    /// run with `--ignored --nocapture`.
    #[test]
    #[cfg(windows)]
    #[ignore = "needs a program that plays something"]
    fn hears_another_program() {
        let process = std::env::var("YTMR_LISTEN_TO").unwrap().parse().unwrap();
        let listener = Listener::start(process);
        let mut spectrum = Spectrum::default();
        let mut most = 0.0f32;
        for i in 0..90 {
            std::thread::sleep(Duration::from_millis(33));
            spectrum.update(Some(&listener), 0.033, 0.3);
            most = spectrum.bands.iter().copied().fold(most, f32::max);
            if i % 10 == 0 {
                let marks: Vec<char> = " .:-=+*#%@".chars().collect();
                let line: String = spectrum
                    .bands
                    .iter()
                    .map(|b| marks[(b * 9.0) as usize])
                    .collect();
                println!("|{line}|");
            }
        }
        assert!(most > 0.3, "heard nothing");
    }
}
