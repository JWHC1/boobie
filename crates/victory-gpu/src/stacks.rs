//! A sampling profiler for threads of ours, off unless `VICTORY_STACKS=<delay s>,<seconds>`
//! asks for it.
//!
//! ETW needs admin rights; this does not. A thread of ours suspends each registered thread
//! about every millisecond, reads its registers, walks its stack with the unwind tables and lets
//! it go on. After the window it logs the functions most often on the stack (inclusive) and on top
//! (self), with each top function's most common caller.
//!
//! While a thread is suspended the sampler takes no lock it could hold: nothing is allocated and
//! nothing is logged until it runs again.

use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT, CONTEXT_FULL_AMD64, GetThreadContext, IMAGEHLP_LINE64, RtlLookupFunctionEntry, RtlVirtualUnwind,
    SYMBOL_INFO, SymFromAddr, SymGetLineFromAddr64, SymInitialize, SymSetOptions, UNW_FLAG_NHANDLER,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentThreadId, OpenThread, ResumeThread, SuspendThread, THREAD_GET_CONTEXT,
    THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
};

/// Frames kept per sample.
const DEPTH: usize = 64;

/// The registered threads: name and handle.
static THREADS: Mutex<Vec<(&'static str, usize)>> = Mutex::new(Vec::new());
static STARTED: AtomicBool = AtomicBool::new(false);

/// `VICTORY_STACKS=<delay s>,<seconds>`.
fn window() -> Option<(f64, f64)> {
    parse_window(&std::env::var("VICTORY_STACKS").ok()?)
}

/// `<delay s>,<seconds>` (seconds 20 when not given).
fn parse_window(v: &str) -> Option<(f64, f64)> {
    let mut parts = v.split(',').map(|p| p.trim().parse::<f64>().ok());
    let delay = parts.next()??;
    let seconds = parts.next().flatten().unwrap_or(20.0);
    (delay >= 0.0 && seconds > 0.0).then_some((delay, seconds))
}

/// [`window`], read once.
fn asked() -> Option<(f64, f64)> {
    static ASKED: std::sync::OnceLock<Option<(f64, f64)>> = std::sync::OnceLock::new();
    *ASKED.get_or_init(window)
}

/// Only threads of the layer register: walking the title's own threads' stacks is not safe (another
/// runtime of this family saw its sampler fault inside the system's unwinder on them).
///
/// Has the calling thread sampled, under `name`, when `VICTORY_STACKS` asks for it.
pub(crate) fn sample_me(name: &'static str) {
    let Some((delay, seconds)) = asked() else { return };
    // SAFETY: a handle to this very thread, with the rights sampling needs.
    let handle = unsafe {
        OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, GetCurrentThreadId())
    };
    if handle.is_null() {
        tracing::warn!(name, "VICTORY_STACKS: this thread could not be opened for sampling");
        return;
    }
    THREADS.lock().unwrap_or_else(|e| e.into_inner()).push((name, handle as usize));
    tracing::info!(name, delay, seconds, "VICTORY_STACKS: this thread will be sampled");
    if STARTED.swap(true, Ordering::AcqRel) {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("victory-stacks".into())
        .spawn(move || sample(delay, seconds));
    if spawned.is_err() {
        tracing::warn!("VICTORY_STACKS: the sampling thread could not be started");
    }
}

/// The registers `GetThreadContext` fills, at the alignment it needs.
#[repr(C, align(16))]
struct Context(CONTEXT);

/// One thread's samples: frame counts and the frames, flattened.
#[derive(Default)]
struct Taken {
    depths: Vec<u8>,
    frames: Vec<u64>,
}

fn sample(delay: f64, seconds: f64) {
    let start = Instant::now() + Duration::from_secs_f64(delay);
    while Instant::now() < start {
        std::thread::sleep(Duration::from_millis(250));
    }
    let threads: Vec<(&'static str, usize)> = THREADS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    tracing::info!(threads = threads.len(), seconds, "VICTORY_STACKS: sampling");
    let mut taken: Vec<Taken> = threads.iter().map(|_| Taken::default()).collect();
    let mut frames = [0u64; DEPTH];
    let end = Instant::now() + Duration::from_secs_f64(seconds);
    let mut rounds = 0u64;
    while Instant::now() < end {
        for ((_, handle), taken) in threads.iter().zip(&mut taken) {
            let handle = *handle as windows_sys::Win32::Foundation::HANDLE;
            // SAFETY: zeroed registers are a valid `CONTEXT`.
            let mut context: Context = unsafe { std::mem::zeroed() };
            context.0.ContextFlags = CONTEXT_FULL_AMD64;
            // SAFETY: a thread handle of ours, opened with the right to suspend it.
            if unsafe { SuspendThread(handle) } == u32::MAX {
                continue;
            }
            // SAFETY: the thread is suspended, so its registers and stack hold still;
            // nothing below allocates or takes a lock it could hold.
            let n = unsafe {
                if GetThreadContext(handle, &mut context.0) != 0 { walk(&mut context.0, &mut frames) } else { 0 }
            };
            // SAFETY: as above; resumes what was suspended just now.
            unsafe { ResumeThread(handle) };
            if n > 0 {
                taken.depths.push(n as u8);
                taken.frames.extend_from_slice(&frames[..n]);
            }
        }
        rounds += 1;
        std::thread::sleep(Duration::from_millis(1));
    }
    for ((name, _), taken) in threads.iter().zip(&taken) {
        report(name, taken, rounds, seconds);
    }
}

/// Walks the stack of `context` into `frames`; returns how many were found.
///
/// # Safety
/// `context` must be the registers of a suspended thread of this process (or this thread's own).
unsafe fn walk(context: &mut CONTEXT, frames: &mut [u64; DEPTH]) -> usize {
    let mut n = 0;
    while n < DEPTH {
        let pc = context.Rip;
        if pc == 0 {
            break;
        }
        frames[n] = pc;
        n += 1;
        let mut base = 0u64;
        // SAFETY: looks the address up in the loaded modules' unwind tables.
        let entry = unsafe { RtlLookupFunctionEntry(pc, &mut base, std::ptr::null_mut()) };
        if entry.is_null() {
            // Only the top frame may be a leaf function, whose return address is at the stack pointer.
            if n > 1 || context.Rsp == 0 || context.Rsp % 8 != 0 {
                break;
            }
            // SAFETY: the stack pointer of a suspended thread of ours points into its stack.
            context.Rip = unsafe { (context.Rsp as *const u64).read() };
            context.Rsp += 8;
            continue;
        }
        let mut handler = std::ptr::null_mut();
        let mut establisher = 0u64;
        // SAFETY: unwinds one frame by the function's own unwind codes, reading its stack.
        unsafe {
            RtlVirtualUnwind(
                UNW_FLAG_NHANDLER,
                base,
                pc,
                entry,
                context,
                &mut handler,
                &mut establisher,
                std::ptr::null_mut(),
            )
        };
        if context.Rip == pc {
            break;
        }
    }
    n
}

/// Names the function at `pc` (a return address unless `top`).
fn name_of(pc: u64, top: bool, names: &mut HashMap<u64, String>) -> String {
    symbols();
    let at = if top { pc } else { pc - 1 };
    names
        .entry(at)
        .or_insert_with(|| {
            // SYMBOL_INFO with room for a long name after it.
            #[repr(C, align(8))]
            struct Buffer([u8; std::mem::size_of::<SYMBOL_INFO>() + 1024]);
            let mut buffer = Buffer([0; std::mem::size_of::<SYMBOL_INFO>() + 1024]);
            let info = buffer.0.as_mut_ptr().cast::<SYMBOL_INFO>();
            let mut displacement = 0u64;
            // SAFETY: the buffer is large and aligned enough for SYMBOL_INFO and its name.
            let found = unsafe {
                (*info).SizeOfStruct = std::mem::size_of::<SYMBOL_INFO>() as u32;
                (*info).MaxNameLen = 1000;
                SymFromAddr(GetCurrentProcess(), at, &mut displacement, info) != 0
            };
            if !found {
                // SAFETY: plain call.
                let error = unsafe { windows_sys::Win32::Foundation::GetLastError() };
                return format!("?{at:#x} ({error})");
            }
            // SAFETY: dbghelp wrote `NameLen` bytes of name.
            let name = unsafe {
                let len = ((*info).NameLen as usize).min(1000);
                std::slice::from_raw_parts((*info).Name.as_ptr().cast::<u8>(), len)
            };
            let name = String::from_utf8_lossy(name).into_owned();
            if name.len() > 150 { format!("{}…", &name[..name.floor_char_boundary(150)]) } else { name }
        })
        .clone()
}

/// Readies dbghelp for this process, once.
fn symbols() {
    static SYMBOLS: std::sync::Once = std::sync::Once::new();
    SYMBOLS.call_once(|| {
        const SYMOPT_UNDNAME: u32 = 0x2;
        const SYMOPT_DEFERRED_LOADS: u32 = 0x4;
        const SYMOPT_FAIL_CRITICAL_ERRORS: u32 = 0x200;
        const SYMOPT_LOAD_LINES: u32 = 0x10;
        // SAFETY: dbghelp for this process, from this one thread.
        unsafe {
            SymSetOptions(SYMOPT_UNDNAME | SYMOPT_DEFERRED_LOADS | SYMOPT_FAIL_CRITICAL_ERRORS | SYMOPT_LOAD_LINES);
            // `<program>.symbols` beside the program first, then its folder: a
            // folder of its own holds the PDB under the name the program was
            // built with, which another build's PDB may have beside it.
            let mut path = std::env::current_exe()
                .ok()
                .and_then(|p| {
                    let dir = p.parent()?.to_string_lossy().into_owned();
                    let stem = p.file_stem()?.to_string_lossy().into_owned();
                    Some(format!("{dir}\\{stem}.symbols;{dir}"))
                })
                .unwrap_or_default()
                .into_bytes();
            path.push(0);
            if SymInitialize(GetCurrentProcess(), path.as_ptr(), 1) == 0 {
                tracing::warn!(
                    error = windows_sys::Win32::Foundation::GetLastError(),
                    "VICTORY_STACKS: no symbols (SymInitialize)"
                );
            }
        }
    });
}

/// The source file (its name) and line of `pc` (a return address unless `top`).
fn line_of(pc: u64, top: bool) -> String {
    symbols();
    let at = if top { pc } else { pc - 1 };
    // SAFETY: zeroed is a valid IMAGEHLP_LINE64; dbghelp fills it.
    let mut line: IMAGEHLP_LINE64 = unsafe { std::mem::zeroed() };
    line.SizeOfStruct = std::mem::size_of::<IMAGEHLP_LINE64>() as u32;
    let mut displacement = 0u32;
    // SAFETY: as above; the file name it gives stays while dbghelp holds the module.
    unsafe {
        if SymGetLineFromAddr64(GetCurrentProcess(), at, &mut displacement, &mut line) == 0 || line.FileName.is_null() {
            return "?".into();
        }
        let file = std::ffi::CStr::from_ptr(line.FileName.cast()).to_string_lossy();
        let file = file.rsplit(['\\', '/']).next().unwrap_or(&file).to_owned();
        format!("{file}:{}", line.LineNumber)
    }
}

fn report(thread: &str, taken: &Taken, rounds: u64, seconds: f64) {
    let samples = taken.depths.len();
    if samples == 0 {
        tracing::warn!(thread, "VICTORY_STACKS: no samples");
        return;
    }
    let mut names = HashMap::new();
    let mut inclusive: HashMap<String, u32> = HashMap::new();
    let mut own: HashMap<String, u32> = HashMap::new();
    // (function, its caller) for the top frame.
    let mut called: HashMap<(String, String), u32> = HashMap::new();
    // (callee, caller) pairs anywhere on the stack, once per sample.
    let mut edges: HashMap<(String, String), u32> = HashMap::new();
    // By the first two frames of ours (and whether the thread waited there).
    let mut ours: HashMap<(String, String, bool), u32> = HashMap::new();
    let mut at = 0;
    let mut seen: Vec<String> = Vec::with_capacity(DEPTH);
    let mut pairs: Vec<(String, String)> = Vec::with_capacity(DEPTH);
    for &depth in &taken.depths {
        let stack = &taken.frames[at..at + depth as usize];
        at += depth as usize;
        seen.clear();
        pairs.clear();
        let named: Vec<String> = stack.iter().enumerate().map(|(i, &pc)| name_of(pc, i == 0, &mut names)).collect();
        for (i, name) in named.iter().enumerate() {
            if !seen.contains(name) {
                seen.push(name.clone());
                *inclusive.entry(name.clone()).or_default() += 1;
            }
            if let Some(caller) = named.get(i + 1)
                && caller != name
            {
                let pair = (name.clone(), caller.clone());
                if !pairs.contains(&pair) {
                    pairs.push(pair.clone());
                    *edges.entry(pair).or_default() += 1;
                }
            }
        }
        *own.entry(named[0].clone()).or_default() += 1;
        let waits = named[0].contains("Wait") || named[0].contains("DelayExecution");
        let at = named.iter().position(|n| n.starts_with("victory_"));
        let mut mine = named.iter().filter(|n| n.starts_with("victory_"));
        let first = mine.next().cloned().unwrap_or_default();
        let second = mine.next().cloned().unwrap_or_default();
        // What a wait of ours went into (a lock, a condition, the kernel).
        // (Waits, and work done outside our code: the driver, the kernel, the C runtime.)
        let into = match at {
            Some(k) if k > 0 => {
                let leaf = &named[k - 1];
                let short = leaf.split("::").last().unwrap_or(leaf);
                format!(" at {} -> {}", line_of(stack[k], k == 0), if waits { leaf.as_str() } else { short })
            }
            _ => String::new(),
        };
        *ours.entry((format!("{first}{into}"), second, waits)).or_default() += 1;
        let caller = named.get(1).cloned().unwrap_or_default();
        *called.entry((named[0].clone(), caller)).or_default() += 1;
    }
    let percent = |n: u32| 100.0 * f64::from(n) / samples as f64;
    tracing::info!(
        thread,
        samples,
        rounds,
        per_second = samples as f64 / seconds,
        "VICTORY_STACKS: samples taken"
    );
    let mut by_inclusive: Vec<_> = inclusive.iter().collect();
    by_inclusive.sort_by(|a, b| b.1.cmp(a.1));
    for &(name, &n) in by_inclusive.iter().take(90) {
        let o = own.get(name).copied().unwrap_or(0);
        // The caller it is most often called from.
        let caller = edges
            .iter()
            .filter(|((callee, _), _)| callee == name)
            .max_by_key(|(_, n)| **n)
            .map(|((_, c), n)| format!("{c} ({:.0} %)", percent(*n)))
            .unwrap_or_default();
        tracing::info!(
            "VICTORY_STACKS {thread} inclusive {:5.1} % self {:5.1} %: {name}  <- {caller}",
            percent(n),
            percent(o)
        );
    }
    let mut by_ours: Vec<_> = ours.iter().collect();
    by_ours.sort_by(|a, b| b.1.cmp(a.1));
    for &((first, second, waits), &n) in by_ours.iter().take(90) {
        let what = if *waits { "waiting" } else { "working" };
        tracing::info!("VICTORY_STACKS {thread} ours {what} {:5.1} %: {first}  <- {second}", percent(n));
    }
    let mut by_own: Vec<_> = called.iter().collect();
    by_own.sort_by(|a, b| b.1.cmp(a.1));
    for &((name, caller), &n) in by_own.iter().take(60) {
        tracing::info!("VICTORY_STACKS {thread} self {:5.1} %: {name}  <- {caller}", percent(n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_is_read() {
        assert_eq!(parse_window("0,0.3"), Some((0.0, 0.3)));
        assert_eq!(parse_window("130"), Some((130.0, 20.0)));
        assert_eq!(parse_window("-1,5"), None);
        assert_eq!(parse_window("x"), None);
    }

    // Walks a busy thread's stack as the sampler does. Without `sample_me` and the variable: other tests
    // run threads of the layer in this process, and they must not register or be sampled.
    #[test]
    fn a_busy_thread_is_sampled_with_its_callers() {
        let stop = std::sync::Arc::new(AtomicBool::new(false));
        let s = stop.clone();
        let (tell, id) = std::sync::mpsc::channel();
        let busy = std::thread::spawn(move || {
            // SAFETY: no arguments.
            tell.send(unsafe { GetCurrentThreadId() }).unwrap();
            let mut x = 1u64;
            while !s.load(Ordering::Relaxed) {
                x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
            }
            x
        });
        let id = id.recv().unwrap();
        std::thread::sleep(Duration::from_millis(50));
        // SAFETY: a thread of this test, alive until `stop`.
        let handle = unsafe { OpenThread(THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION, 0, id) };
        assert!(!handle.is_null());
        let mut frames = [0u64; DEPTH];
        let mut context: Context = unsafe { std::mem::zeroed() };
        context.0.ContextFlags = CONTEXT_FULL_AMD64;
        let n = unsafe {
            assert_ne!(SuspendThread(handle), u32::MAX);
            let n = if GetThreadContext(handle, &mut context.0) != 0 { walk(&mut context.0, &mut frames) } else { 0 };
            ResumeThread(handle);
            windows_sys::Win32::Foundation::CloseHandle(handle);
            n
        };
        stop.store(true, Ordering::Relaxed);
        busy.join().unwrap();
        let mut names = HashMap::new();
        let named: Vec<String> = frames[..n].iter().enumerate().map(|(i, &pc)| name_of(pc, i == 0, &mut names)).collect();
        eprintln!("{named:#?}");
        assert!(n >= 3, "{n} frames");
    }
}
