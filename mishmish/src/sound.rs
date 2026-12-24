//! Its small sounds, made of nothing but numbers. Each is played by a thread
//! of its own that opens the speakers, waits and closes them again, so nothing
//! is held while it is silent.
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sound {
    Chirp,
    Giggle,
    Yawn,
    Snore,
    Thud,
    Knock,
    Munch,
    Purr,
    Hop,
    Hum,
    /// Paper.
    Rustle,
    /// Its balloon.
    Pop,
    /// Its shorts, as the air comes in.
    Flap,
    /// Through its fur.
    Comb,
    /// What cuts that by itself.
    Buzz,
    /// The scissors.
    Snip,
    /// Air.
    Puff,
    /// Its old back.
    Groan,
}

const RATE: f32 = 44_100.0;
/// More than these at once are left out.
const MOST: u32 = 3;
static PLAYING: AtomicU32 = AtomicU32::new(0);

/// `volume` is in percent. It never waits, and a computer without speakers is
/// no error.
pub fn play(sound: Sound, volume: u32) {
    if volume == 0 {
        return;
    }
    if PLAYING.fetch_add(1, SeqCst) >= MOST {
        PLAYING.fetch_sub(1, SeqCst);
        return;
    }
    let run = move || {
        // Twice as many percent sound twice as loud.
        let loud = (volume.min(100) as f32 / 100.0).powf(1.7) * 0.8;
        speak(&wave(sound).iter().map(|s| (s.clamp(-1.0, 1.0) * loud * 32_000.0) as i16).collect::<Vec<_>>());
        PLAYING.fetch_sub(1, SeqCst);
    };
    if std::thread::Builder::new().name("mishmish-sound".into()).stack_size(256 << 10).spawn(run).is_err() {
        PLAYING.fetch_sub(1, SeqCst);
    }
}

fn speak(samples: &[i16]) {
    let rate = RATE as u32;
    let format = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: rate, nAvgBytesPerSec: rate * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
    let size = size_of::<WAVEHDR>() as u32;
    unsafe {
        let Ok(done) = CreateEventW(None, false, false, None) else { return };
        let mut out = HWAVEOUT::default();
        if waveOutOpen(Some(&mut out), WAVE_MAPPER, &format, Some(done.0 as usize), None, CALLBACK_EVENT) == 0 {
            let mut head = WAVEHDR { lpData: windows::core::PSTR(samples.as_ptr() as *mut u8), dwBufferLength: samples.len() as u32 * 2, ..Default::default() };
            if waveOutPrepareHeader(out, &mut head, size) == 0 {
                if waveOutWrite(out, &mut head, size) == 0 {
                    // The event is set by opening too, hence the look at the head.
                    let most = std::time::Instant::now() + std::time::Duration::from_secs(5);
                    while std::ptr::read_volatile(&raw const head.dwFlags) & WHDR_DONE == 0 && std::time::Instant::now() < most {
                        WaitForSingleObject(done, 500);
                    }
                    waveOutReset(out);
                }
                waveOutUnprepareHeader(out, &mut head, size);
            }
            waveOutClose(out);
        }
        let _ = CloseHandle(done);
    }
}

/// A voice whose height is told for each moment, from 0 to 1 of its length.
/// `soft` takes the overtones away.
fn voice(to: &mut Vec<f32>, at: f32, secs: f32, loud: f32, soft: f32, high: impl Fn(f32) -> f32) {
    let (start, long) = ((at * RATE) as usize, (secs * RATE) as usize);
    if to.len() < start + long {
        to.resize(start + long, 0.0);
    }
    let mut turn = 0.0f32;
    for n in 0..long {
        let t = n as f32 / long as f32;
        turn = (turn + high(t) / RATE) % 1.0;
        let a = turn * TAU;
        let sound = a.sin() + soft * (0.45 * (2.0 * a).sin() + 0.2 * (3.0 * a).sin());
        to[start + n] += sound * swell(n as f32 / RATE, secs) * loud;
    }
}

/// In within a hundredth of a second, and slowly out.
fn swell(now: f32, secs: f32) -> f32 {
    (now / 0.012).min(1.0) * (1.0 - now / secs).clamp(0.0, 1.0).powf(0.7) * ((secs - now) / 0.012).clamp(0.0, 1.0)
}

/// Breath: noise with the highs and the lows taken away.
fn breath(to: &mut Vec<f32>, at: f32, secs: f32, loud: impl Fn(f32) -> f32, low: f32, high: f32) {
    let (start, long) = ((at * RATE) as usize, (secs * RATE) as usize);
    if to.len() < start + long {
        to.resize(start + long, 0.0);
    }
    let (mut seed, mut a, mut b, mut c) = (0x2545_F491u32, 0.0f32, 0.0f32, 0.0f32);
    let step = |hz: f32| 1.0 - (-TAU * hz / RATE).exp();
    let (up, down) = (step(high), step(low));
    for n in 0..long {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
        a += (noise - a) * up;
        b += (a - b) * up;
        c += (b - c) * down;
        to[start + n] += (b - c) * loud(n as f32 / long as f32) * swell(n as f32 / RATE, secs);
    }
}

/// Between numbers, evenly spread over its length.
fn along(points: &[f32], t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0) * (points.len() - 1) as f32;
    let n = (x as usize).min(points.len() - 2);
    let f = x - n as f32;
    points[n] + (points[n + 1] - points[n]) * f * f * (3.0 - 2.0 * f)
}

fn wave(sound: Sound) -> Vec<f32> {
    let mut s = Vec::new();
    let to = &mut s;
    match sound {
        Sound::Chirp => {
            voice(to, 0.0, 0.11, 0.5, 0.3, |t| along(&[780.0, 1180.0, 1100.0], t));
            voice(to, 0.12, 0.17, 0.55, 0.3, |t| along(&[980.0, 1480.0, 1300.0], t));
        }
        Sound::Giggle => {
            for n in 0..5 {
                let high = [880.0, 960.0, 900.0, 820.0, 740.0][n];
                voice(to, n as f32 * 0.115, 0.09, 0.5 - n as f32 * 0.05, 0.7, |t| high * along(&[0.92, 1.15, 0.85], t));
            }
        }
        Sound::Yawn => {
            voice(to, 0.0, 1.25, 0.38, 0.5, |t| along(&[430.0, 620.0, 640.0, 420.0, 260.0], t) * (1.0 + 0.012 * (t * 40.0).sin()));
            breath(to, 0.0, 1.35, |t| 0.35 * along(&[0.2, 1.0, 0.8, 0.4], t), 500.0, 2400.0);
        }
        Sound::Snore => {
            // In, with a rattle, and out with a small whistle.
            breath(to, 0.0, 0.75, |t| 2.4 * along(&[0.1, 0.8, 1.0], t) * (0.55 + 0.45 * (t * 0.75 * 34.0 * TAU).sin()), 90.0, 420.0);
            breath(to, 0.95, 0.75, |t| 0.8 * along(&[0.4, 1.0, 0.1], t), 300.0, 1100.0);
            voice(to, 1.0, 0.55, 0.06, 0.0, |t| along(&[880.0, 760.0, 620.0], t));
        }
        Sound::Thud => {
            voice(to, 0.0, 0.2, 0.9, 0.2, |t| 52.0 + 95.0 * (-t * 7.0).exp());
            breath(to, 0.0, 0.09, |t| 1.6 * (-t * 5.0).exp(), 80.0, 700.0);
        }
        Sound::Knock => {
            // On glass: a dull tap, and what rings after it.
            for at in [0.0, 0.17, 0.34] {
                let ring = |hz: f32, secs: f32, loud: f32, to: &mut Vec<f32>| voice(to, at, secs, loud, 0.0, |_| hz);
                ring(410.0, 0.05, 0.5, to);
                ring(1730.0, 0.07, 0.3, to);
                ring(2890.0, 0.05, 0.14, to);
                breath(to, at, 0.03, |t| 0.9 * (-t * 6.0).exp(), 300.0, 3000.0);
            }
        }
        Sound::Munch => {
            for (n, at) in [0.0, 0.2, 0.41].into_iter().enumerate() {
                breath(to, at, 0.13, |t| (1.5 - n as f32 * 0.2) * (0.35 + 0.65 * (t * (5.0 + n as f32) * TAU).sin().abs()), 500.0, 3200.0);
                voice(to, at + 0.02, 0.1, 0.16, 0.6, |t| along(&[260.0, 330.0, 240.0], t));
            }
        }
        Sound::Purr => {
            breath(to, 0.0, 1.4, |t| 2.6 * along(&[0.3, 1.0, 1.0, 0.3], t) * (0.5 + 0.5 * (t * 1.4 * 25.0 * TAU).sin()).powi(2), 60.0, 320.0);
            voice(to, 0.0, 1.4, 0.10, 0.6, |t| 92.0 + 5.0 * (t * TAU).sin());
        }
        Sound::Hop => voice(to, 0.0, 0.15, 0.5, 0.3, |t| along(&[330.0, 520.0, 840.0], t)),
        Sound::Hum => {
            for (at, secs, high) in [(0.0, 0.26, 392.0), (0.26, 0.26, 440.0), (0.52, 0.26, 523.25), (0.78, 0.5, 440.0)] {
                voice(to, at, secs, 0.34, 0.25, |t| high * (1.0 + 0.008 * (t * secs * 5.5 * TAU).sin()));
            }
        }
        Sound::Rustle => {
            // It crackles a few times, never twice as loud.
            for (at, secs, loud) in [(0.0, 0.16, 0.8), (0.13, 0.11, 0.5), (0.25, 0.19, 0.7)] {
                breath(to, at, secs, |t| loud * (0.2 + 0.8 * ((t * 7.3 * TAU).sin() * (t * 17.9 * TAU).sin()).abs()), 1500.0, 7500.0);
            }
        }
        Sound::Pop => {
            breath(to, 0.0, 0.12, |t| 2.2 * (-t * 9.0).exp(), 250.0, 5000.0);
            voice(to, 0.0, 0.12, 0.5, 0.2, |t| 120.0 + 340.0 * (-t * 9.0).exp());
        }
        Sound::Flap => {
            breath(to, 0.0, 0.30, |t| 3.0 * along(&[0.1, 1.0, 0.45, 0.2], t), 110.0, 900.0);
            breath(to, 0.24, 0.16, |t| 1.6 * (1.0 - t), 110.0, 700.0);
        }
        Sound::Comb => breath(to, 0.0, 0.34, |t| 1.1 * along(&[0.2, 1.0, 0.5], t) * (0.6 + 0.4 * (t * 17.0 * TAU).sin()), 1200.0, 5200.0),
        Sound::Buzz => {
            // It works a little harder where the fur is.
            voice(to, 0.0, 1.15, 0.24, 1.0, |t| along(&[118.0, 124.0, 112.0, 121.0], t));
            breath(to, 0.0, 1.15, |t| 0.35 * (0.6 + 0.4 * (t * 1.15 * 120.0 * TAU).sin()), 700.0, 3600.0);
        }
        Sound::Snip => {
            for (at, high) in [(0.0, 3100.0), (0.085, 3900.0)] {
                voice(to, at, 0.05, 0.20, 0.0, |_| high);
                breath(to, at, 0.05, |t| 1.5 * (-t * 4.0).exp(), 1800.0, 7000.0);
            }
        }
        Sound::Puff => breath(to, 0.0, 0.42, |t| 2.0 * along(&[0.3, 1.0, 0.5, 0.1], t), 350.0, 1800.0),
        Sound::Groan => voice(to, 0.0, 0.62, 0.34, 0.6, |t| along(&[300.0, 340.0, 250.0, 190.0], t) * (1.0 + 0.02 * (t * 24.0).sin())),
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Sound; 18] = [Sound::Comb, Sound::Buzz, Sound::Snip, Sound::Puff, Sound::Groan, Sound::Chirp, Sound::Giggle, Sound::Yawn, Sound::Snore, Sound::Thud, Sound::Knock, Sound::Munch, Sound::Purr, Sound::Hop, Sound::Hum, Sound::Rustle, Sound::Pop, Sound::Flap];

    #[test]
    fn they_are_short_and_neither_click_nor_crack() {
        for sound in ALL {
            let s = wave(sound);
            let secs = s.len() as f32 / RATE;
            let peak = s.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            let whole = (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
            println!("{sound:?}: {secs:.2} s, peak {peak:.2}, loud {whole:.3}");
            assert!((0.1..2.0).contains(&secs) && (0.12..=1.0).contains(&peak) && whole > 0.03, "{sound:?} {secs} {peak} {whole}");
            assert!(s[0].abs() < 0.02 && s[s.len() - 1].abs() < 0.02, "{sound:?}");
            assert!((s.iter().sum::<f32>() / s.len() as f32).abs() < 0.02, "{sound:?}");
        }
    }

    /// Plays them through the speakers, too quietly to disturb anybody; a louder
    /// one with `MISHMISH_VOLUME=40`: `cargo test sound -- --ignored`.
    #[test]
    #[ignore]
    fn they_are_heard() {
        let volume = std::env::var("MISHMISH_VOLUME").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
        for sound in ALL {
            let now = std::time::Instant::now();
            play(sound, volume);
            assert!(now.elapsed().as_millis() < 20);
            while PLAYING.load(SeqCst) > 0 {
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            println!("{sound:?}: over after {:?}", now.elapsed());
        }
    }
}
