//! Plays the recitation of verses, one after the other without a gap, and the
//! long recordings of the adhkar while they still arrive. It has a thread and
//! the sound card only while something plays.
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use windows::core::{implement, s, w, Error, Interface, Ref, Result, HRESULT};
use windows::Win32::Foundation::{CloseHandle, E_NOTIMPL, HANDLE, STG_E_INVALIDFUNCTION, S_FALSE, S_OK};
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

type Reads = Box<dyn Fn(u64) -> Option<(Vec<u8>, u64)> + Send + Sync>;
pub type Gets = Arc<dyn Fn(usize) -> Option<Vec<u8>> + Send + Sync>;

pub enum What {
    /// The first one, which comes after one, and the file of each.
    Verses(usize, Box<dyn Fn(usize) -> Option<usize> + Send>, Gets),
    /// Its name, and what is in it from a place on, with the whole length. It
    /// goes on where it was stopped.
    Long(String, Reads),
    /// Sound that is there already, on one channel.
    Samples(Vec<i16>),
}

#[derive(PartialEq, Debug)]
pub enum Heard {
    /// This verse is heard now.
    Began(usize),
    Over,
    Failed,
}

/// Stops when it is dropped.
pub struct Playing(Arc<AtomicBool>);

impl Drop for Playing {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

/// `loud` is from 0 to 100, and can change while it plays.
pub fn play(what: What, loud: Arc<AtomicU32>, tell: impl Fn(Heard) + Send + 'static) -> Playing {
    let stop = Arc::new(AtomicBool::new(false));
    let own = stop.clone();
    std::thread::spawn(move || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let ready = media().is_some_and(|m| (m.start)(MF_VERSION, MFSTARTUP_LITE).is_ok());
        let done = match what {
            What::Samples(all) => samples(&all, &loud, &own, &tell),
            _ if !ready => Err(Error::from_hresult(E_NOTIMPL)),
            What::Verses(first, after, get) => verses(first, &*after, get, &loud, &own, &tell),
            What::Long(name, reads) => long(&name, reads, &loud, &own, &tell),
        };
        if !own.load(Ordering::Acquire) {
            tell(if done.is_ok() { Heard::Over } else { Heard::Failed });
        }
        if let Some(m) = media().filter(|_| ready) {
            let _ = (m.end)();
        }
        CoUninitialize();
    });
    Playing(stop)
}

/// Windows' own decoder. The editions without it ("N") have everything else of
/// Flix Desk: so it is looked for only when something is to be heard.
struct Media {
    start: unsafe extern "system" fn(u32, u32) -> HRESULT,
    end: unsafe extern "system" fn() -> HRESULT,
    stream: unsafe extern "system" fn(*mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> HRESULT,
    kind: unsafe extern "system" fn(*mut *mut core::ffi::c_void) -> HRESULT,
    reader: unsafe extern "system" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> HRESULT,
}

fn media() -> Option<&'static Media> {
    static MEDIA: std::sync::OnceLock<Option<Media>> = std::sync::OnceLock::new();
    MEDIA
        .get_or_init(|| unsafe {
            let open = |name| LoadLibraryExW(name, None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok();
            let (all, read) = (open(w!("mfplat.dll"))?, open(w!("mfreadwrite.dll"))?);
            // Each is what its name says, as Windows documents it.
            Some(Media {
                start: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(all, s!("MFStartup"))?),
                end: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(all, s!("MFShutdown"))?),
                stream: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(all, s!("MFCreateMFByteStreamOnStream"))?),
                kind: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(all, s!("MFCreateMediaType"))?),
                reader: std::mem::transmute::<unsafe extern "system" fn() -> isize, _>(GetProcAddress(read, s!("MFCreateSourceReaderFromByteStream"))?),
            })
        })
        .as_ref()
}

/// What one of them has made.
unsafe fn made<T: Interface>(how: impl FnOnce(*mut *mut core::ffi::c_void) -> HRESULT) -> Result<T> {
    let mut new = std::ptr::null_mut();
    how(&mut new).ok()?;
    Ok(T::from_raw(new))
}

// ================= from a file to samples =================
#[derive(Clone, Copy, PartialEq)]
struct Kind {
    rate: u32,
    channels: u16,
}

struct Decoder {
    reader: IMFSourceReader,
    kind: Kind,
}

const AUDIO: u32 = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

impl Decoder {
    unsafe fn new(stream: &IStream) -> Result<Self> {
        let m = media().ok_or(Error::from_hresult(E_NOTIMPL))?;
        let bytes: IMFByteStream = made(|to| (m.stream)(stream.as_raw(), to))?;
        if let Ok(about) = bytes.cast::<IMFAttributes>() {
            let _ = about.SetString(&MF_BYTESTREAM_CONTENT_TYPE, w!("audio/mpeg"));
        }
        let reader: IMFSourceReader = made(|to| (m.reader)(bytes.as_raw(), std::ptr::null_mut(), to))?;
        let kind: IMFMediaType = made(|to| (m.kind)(to))?;
        kind.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
        kind.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
        kind.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
        reader.SetCurrentMediaType(AUDIO, None, &kind)?;
        let now = reader.GetCurrentMediaType(AUDIO)?;
        let kind = Kind { rate: now.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND)?, channels: now.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS)? as u16 };
        Ok(Self { reader, kind })
    }

    /// The next samples and when they are, in units of 100 ns.
    unsafe fn next(&self) -> Result<Option<(i64, Vec<i16>)>> {
        loop {
            let (mut how, mut at, mut sample) = (0, 0, None);
            self.reader.ReadSample(AUDIO, 0, None, Some(&mut how), Some(&mut at), Some(&mut sample))?;
            if how & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
                return Ok(None);
            }
            let Some(sample) = sample else { continue };
            let buffer = sample.ConvertToContiguousBuffer()?;
            let (mut from, mut size) = (std::ptr::null_mut(), 0);
            buffer.Lock(&mut from, None, Some(&mut size))?;
            let out = std::slice::from_raw_parts(from.cast::<i16>(), size as usize / 2).to_vec();
            buffer.Unlock()?;
            return Ok(Some((at, out)));
        }
    }
}

/// A whole verse, without the silence at both its ends.
unsafe fn verse(file: Vec<u8>) -> Result<(Kind, Vec<i16>)> {
    let size = file.len() as u64;
    let from = Decoder::new(&Flow::stream(Box::new(move |at| Some((file.get(at as usize..)?.to_vec(), size)))))?;
    let mut all = Vec::new();
    while let Some((_, mut part)) = from.next()? {
        all.append(&mut part);
    }
    let (start, end) = voice(&all, from.kind);
    all.truncate(end);
    all.drain(..start);
    Ok((from.kind, all))
}

/// Where the voice begins and ends: windows of 10 ms, against the loudest.
fn voice(all: &[i16], kind: Kind) -> (usize, usize) {
    let each = kind.channels.max(1) as usize;
    let (n, win) = (all.len() / each, (kind.rate as usize / 100).max(1));
    let at = |i: usize| all[i * each] as f32 / 32768.0;
    let peak = (0..n).step_by(3).map(|i| at(i).abs()).fold(0.0, f32::max);
    let least = (peak * 0.04).max(0.003);
    let loud = |w: &usize| {
        let (a, b) = (w * win, ((w + 1) * win).min(n));
        ((a..b).map(|i| at(i) * at(i)).sum::<f32>() / (b - a).max(1) as f32).sqrt() > least
    };
    let many = n.div_ceil(win);
    let (Some(first), Some(last)) = ((0..many).find(loud), (0..many).rev().find(loud)) else { return (0, all.len()) };
    let rate = kind.rate as usize;
    ((first * win).saturating_sub(rate / 25) * each, ((last + 1) * win + rate * 6 / 100).min(n) * each)
}

/// What the decoder reads from: bytes that somebody has or is getting.
#[implement(IStream)]
struct Flow {
    reads: Reads,
    /// Where it is, the whole length, and the piece that is here.
    state: Mutex<(u64, u64, u64, Vec<u8>)>,
}

impl Flow {
    fn stream(reads: Reads) -> IStream {
        Self { reads, state: Mutex::default() }.into()
    }

    /// The bytes at a place, as many as there are at once.
    fn at(&self, state: &mut (u64, u64, u64, Vec<u8>), place: u64) -> bool {
        if place >= state.2 && place < state.2 + state.3.len() as u64 {
            return true;
        }
        match (self.reads)(place) {
            Some((bytes, size)) if !bytes.is_empty() => {
                (state.1, state.2, state.3) = (size, place, bytes);
                true
            }
            _ => false,
        }
    }
}

impl ISequentialStream_Impl for Flow_Impl {
    fn Read(&self, to: *mut core::ffi::c_void, long: u32, got: *mut u32) -> HRESULT {
        let mut state = self.state.lock().unwrap();
        let mut n = 0;
        while n < long as usize {
            let place = state.0;
            if state.1 > 0 && place >= state.1 || !self.at(&mut state, place) {
                break;
            }
            let from = &state.3[(place - state.2) as usize..];
            let part = from.len().min(long as usize - n);
            unsafe { std::ptr::copy_nonoverlapping(from.as_ptr(), to.cast::<u8>().add(n), part) };
            n += part;
            state.0 += part as u64;
        }
        if !got.is_null() {
            unsafe { *got = n as u32 };
        }
        if n == long as usize { S_OK } else { S_FALSE }
    }

    fn Write(&self, _: *const core::ffi::c_void, _: u32, _: *mut u32) -> HRESULT {
        E_NOTIMPL
    }
}

impl IStream_Impl for Flow_Impl {
    fn Seek(&self, by: i64, from: STREAM_SEEK, now: *mut u64) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        let from = match from {
            STREAM_SEEK_SET => 0,
            STREAM_SEEK_CUR => state.0,
            _ => {
                self.at(&mut state, 0);
                state.1
            }
        };
        state.0 = from.checked_add_signed(by).ok_or(Error::from_hresult(STG_E_INVALIDFUNCTION))?;
        if !now.is_null() {
            unsafe { *now = state.0 };
        }
        Ok(())
    }

    fn Stat(&self, to: *mut STATSTG, _: &STATFLAG) -> Result<()> {
        let mut state = self.state.lock().unwrap();
        if state.1 == 0 && !self.at(&mut state, 0) {
            return Err(Error::from_hresult(STG_E_INVALIDFUNCTION));
        }
        unsafe { *to = STATSTG { r#type: STGTY_STREAM.0 as u32, cbSize: state.1, ..Default::default() } };
        Ok(())
    }

    fn SetSize(&self, _: u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn CopyTo(&self, _: Ref<IStream>, _: u64, _: *mut u64, _: *mut u64) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Commit(&self, _: &STGC) -> Result<()> {
        Ok(())
    }

    fn Revert(&self) -> Result<()> {
        Ok(())
    }

    fn LockRegion(&self, _: u64, _: u64, _: &LOCKTYPE) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn UnlockRegion(&self, _: u64, _: u64, _: u32) -> Result<()> {
        Err(E_NOTIMPL.into())
    }

    fn Clone(&self) -> Result<IStream> {
        Err(E_NOTIMPL.into())
    }
}

// ================= from samples to the ear =================
/// So many pieces of a twentieth of a second wait for their turn.
const WAIT: usize = 5;

struct Piece {
    head: WAVEHDR,
    samples: Vec<i16>,
    /// The verse that begins with it.
    begins: Option<usize>,
}

struct Out<'a> {
    device: HWAVEOUT,
    event: HANDLE,
    kind: Kind,
    row: VecDeque<Box<Piece>>,
    /// Too few for a piece of their own.
    rest: Vec<i16>,
    begins: Option<usize>,
    gain: f32,
    loud: &'a AtomicU32,
    stop: &'a AtomicBool,
    tell: &'a dyn Fn(Heard),
}

const HEAD: u32 = size_of::<WAVEHDR>() as u32;

impl<'a> Out<'a> {
    unsafe fn new(kind: Kind, loud: &'a AtomicU32, stop: &'a AtomicBool, tell: &'a dyn Fn(Heard)) -> Result<Self> {
        let event = CreateEventW(None, false, false, None)?;
        let each = kind.channels * 2;
        let about = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: kind.channels, nSamplesPerSec: kind.rate, nAvgBytesPerSec: kind.rate * each as u32, nBlockAlign: each, wBitsPerSample: 16, cbSize: 0 };
        let mut device = HWAVEOUT::default();
        if waveOutOpen(Some(&mut device), WAVE_MAPPER, &about, Some(event.0 as usize), None, CALLBACK_EVENT) != 0 {
            let _ = CloseHandle(event);
            return Err(Error::from_hresult(E_NOTIMPL));
        }
        let gain = level(loud);
        Ok(Self { device, event, kind, row: VecDeque::new(), rest: Vec::new(), begins: None, gain, loud, stop, tell })
    }

    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    /// Takes away what was heard, and says which verse is being heard now.
    unsafe fn heard(&mut self) {
        while let Some(first) = self.row.front_mut() {
            if (&raw const first.head.dwFlags).read_unaligned() & WHDR_DONE == 0 {
                if let Some(verse) = first.begins.take() {
                    (self.tell)(Heard::Began(verse));
                }
                break;
            }
            if let Some(verse) = first.begins.take() {
                (self.tell)(Heard::Began(verse));
            }
            waveOutUnprepareHeader(self.device, &mut first.head, HEAD);
            self.row.pop_front();
        }
    }

    /// Waits until fewer than so many are left. Says whether to go on.
    unsafe fn wait(&mut self, fewer: usize) -> bool {
        loop {
            self.heard();
            if self.stopped() {
                return false;
            }
            if self.row.len() < fewer {
                return true;
            }
            WaitForSingleObject(self.event, 100);
        }
    }

    unsafe fn piece(&mut self, mut samples: Vec<i16>) -> bool {
        if !self.wait(WAIT) {
            return false;
        }
        // From the last loudness to the new one, without a click.
        let (from, to, n) = (self.gain, level(self.loud), samples.len().max(1) as f32);
        for (i, s) in samples.iter_mut().enumerate() {
            *s = (*s as f32 * (from + (to - from) * i as f32 / n)) as i16;
        }
        self.gain = to;
        let mut piece = Box::new(Piece { head: WAVEHDR::default(), samples, begins: self.begins.take() });
        piece.head.lpData = windows::core::PSTR(piece.samples.as_mut_ptr().cast());
        piece.head.dwBufferLength = piece.samples.len() as u32 * 2;
        waveOutPrepareHeader(self.device, &mut piece.head, HEAD);
        waveOutWrite(self.device, &mut piece.head, HEAD);
        self.row.push_back(piece);
        self.heard();
        true
    }

    /// Says whether to go on.
    unsafe fn put(&mut self, samples: &[i16]) -> bool {
        self.rest.extend_from_slice(samples);
        let long = (self.kind.rate / 20) as usize * self.kind.channels as usize;
        while self.rest.len() >= long {
            let rest = self.rest.split_off(long);
            let now = std::mem::replace(&mut self.rest, rest);
            if !self.piece(now) {
                return false;
            }
        }
        true
    }

    unsafe fn end(&mut self) -> bool {
        let rest = std::mem::take(&mut self.rest);
        (rest.is_empty() || self.piece(rest)) && self.wait(1)
    }
}

impl Drop for Out<'_> {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.device);
            for piece in &mut self.row {
                waveOutUnprepareHeader(self.device, &mut piece.head, HEAD);
            }
            waveOutClose(self.device);
            let _ = CloseHandle(self.event);
        }
    }
}

/// An ear hears half of it as much more than half.
fn level(loud: &AtomicU32) -> f32 {
    (loud.load(Ordering::Relaxed).min(100) as f32 / 100.0).powi(2)
}

unsafe fn verses(first: usize, after: &dyn Fn(usize) -> Option<usize>, get: Gets, loud: &AtomicU32, stop: &AtomicBool, tell: &dyn Fn(Heard)) -> Result<()> {
    // The next one is made ready while this one is heard.
    let fetch = |n: usize| {
        let (to, ready) = mpsc::channel();
        let get = get.clone();
        std::thread::spawn(move || {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let _ = to.send(get(n).ok_or(Error::from_hresult(E_NOTIMPL)).and_then(|file| verse(file)));
            CoUninitialize();
        });
        ready
    };
    let (mut now, mut ready) = (first, fetch(first));
    let mut out: Option<Out> = None;
    loop {
        let got = loop {
            match ready.recv_timeout(std::time::Duration::from_millis(100)) {
                Ok(got) => break got,
                Err(mpsc::RecvTimeoutError::Disconnected) => return Err(Error::from_hresult(E_NOTIMPL)),
                Err(_) => {
                    if let Some(out) = &mut out {
                        out.heard();
                    }
                    if stop.load(Ordering::Acquire) {
                        return Ok(());
                    }
                }
            }
        };
        let Ok((kind, samples)) = got else {
            // What is still waiting is heard to its end.
            let all = out.as_mut().map(|o| o.end());
            return if all.is_some() { Ok(()) } else { Err(Error::from_hresult(E_NOTIMPL)) };
        };
        if out.as_ref().is_none_or(|o| o.kind != kind) {
            if let Some(out) = &mut out {
                out.end();
            }
            drop(out.take());
            out = Some(Out::new(kind, loud, stop, tell)?);
        }
        let out = out.as_mut().unwrap();
        out.begins = Some(now);
        let next = after(now).map(|n| (n, fetch(n)));
        if !out.put(&samples) {
            return Ok(());
        }
        // Asked again: it can have been switched off meanwhile.
        match next.filter(|(n, _)| after(now) == Some(*n)) {
            Some((n, of)) => (now, ready) = (n, of),
            None => {
                out.end();
                return Ok(());
            }
        }
    }
}

/// How many of `What::Samples` are a second.
pub const RATE: u32 = 44_100;

unsafe fn samples(all: &[i16], loud: &AtomicU32, stop: &AtomicBool, tell: &dyn Fn(Heard)) -> Result<()> {
    let mut out = Out::new(Kind { rate: RATE, channels: 1 }, loud, stop, tell)?;
    if out.put(all) {
        out.end();
    }
    Ok(())
}

unsafe fn long(name: &str, reads: Reads, loud: &AtomicU32, stop: &AtomicBool, tell: &dyn Fn(Heard)) -> Result<()> {
    static LEFT: Mutex<Option<HashMap<String, i64>>> = Mutex::new(None);
    let from = Decoder::new(&Flow::stream(reads))?;
    // Without a name nobody asks for the rest.
    let left = LEFT.lock().unwrap().get_or_insert_default().remove(name);
    if let Some(at) = left {
        let _ = from.reader.SetCurrentPosition(&windows::core::GUID::zeroed(), &PROPVARIANT::from(at));
    }
    let mut out = Out::new(from.kind, loud, stop, tell)?;
    out.begins = Some(0);
    let mut now = 0;
    while let Some((at, samples)) = from.next()? {
        now = at;
        if !out.put(&samples) {
            break;
        }
    }
    if (out.stopped() || !out.end()) && !name.is_empty() {
        // A quarter of a second still waited for its turn.
        LEFT.lock().unwrap().get_or_insert_default().insert(name.to_owned(), (now - 2_500_000).max(0));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_cut() {
        let kind = Kind { rate: 1000, channels: 2 };
        // A second of nothing, a second of voice, and nothing again.
        let all: Vec<i16> = (0..3000).flat_map(|i| [if (1000..2000).contains(&i) { if i % 2 == 0 { 9000 } else { -9000 } } else { 3 }; 2]).collect();
        let (a, b) = voice(&all, kind);
        assert_eq!((a, b), (960 * 2, 2060 * 2));
        assert_eq!(voice(&[0; 100], kind), (0, 100));
    }

    /// The recording that comes with the program, silently.
    #[test]
    fn a_recording_is_heard_to_its_end() {
        let all: &'static [u8] = include_bytes!("../sounds/falah.mp3");
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            // A server has no decoder.
            let Some(m) = media() else { return };
            (m.start)(MF_VERSION, MFSTARTUP_LITE).unwrap();
            let (kind, samples) = verse(all.to_vec()).unwrap();
            let long = samples.len() as f32 / kind.channels as f32 / kind.rate as f32;
            assert!((8.0..16.0).contains(&long), "{long}");
        }
    }

    /// Needs a sound card.
    #[test]
    #[ignore]
    fn it_plays_and_stops() {
        let all: &'static [u8] = include_bytes!("../sounds/falah.mp3");
        let (to, heard) = mpsc::channel();
        let quiet = Arc::new(AtomicU32::new(0));
        let mine = to.clone();
        let one = play(What::Verses(3, Box::new(|n| (n < 4).then_some(n + 1)), Arc::new(move |_| Some(all.to_vec()))), quiet.clone(), move |h| drop(mine.send(h)));
        let second = std::time::Duration::from_secs;
        assert_eq!(heard.recv_timeout(second(5)).unwrap(), Heard::Began(3));
        assert_eq!(heard.recv_timeout(second(20)).unwrap(), Heard::Began(4));
        drop(one);
        assert!(heard.recv_timeout(second(1)).is_err());
        let mine = to.clone();
        let one = play(What::Long("a".into(), Box::new(move |at| Some((all.get(at as usize..)?.iter().take(9000).copied().collect(), all.len() as u64)))), quiet.clone(), move |h| drop(mine.send(h)));
        assert_eq!(heard.recv_timeout(second(5)).unwrap(), Heard::Began(0));
        std::thread::sleep(second(2));
        drop(one);
        let one = play(What::Verses(0, Box::new(|_| None), Arc::new(|_| None)), quiet, move |h| drop(to.send(h)));
        assert_eq!(heard.recv_timeout(second(5)).unwrap(), Heard::Failed);
        drop(one);
    }
}
