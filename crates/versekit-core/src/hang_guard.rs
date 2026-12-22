// VerseKit — companion for Star Citizen.
// Copyright (C) 2026 Xharig
//
// SPDX-License-Identifier: GPL-3.0-only
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, version 3.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

//! The hang guard: a thread of its own notices when the thread of a window stops answering for [`LIMIT`] and notes
//! in the error log what every thread of the process does at that moment (its stack), once per hang, and once more
//! when the window answers again. It never ends or wakes anything.
//!
//! ⚠ Why it exists: on 29.11.2026 the main window froze for a player with the processor at rest, and nothing said
//! where. A frozen window draws nothing, so the error log is the only place where such a moment can be seen.
//!
//! How a window is watched (Windows): the guard sends it the empty message `WM_NULL` and waits for the answer. A
//! window answers as soon as its thread takes its messages, also while it is minimised or moved; it does not while
//! its thread waits for a lock, a file or the network. This is the measure Windows itself uses for "not responding".
//!
//! How a stack is read without a library of others: each thread is held for a moment (`SuspendThread`), its
//! registers are read, its calls are unwound with the unwind tables of the program (`RtlVirtualUnwind`), and it runs
//! on. Nothing is allocated while a thread is held: it may hold the lock of the heap. Each place is named by its
//! module and offset (`versekit.exe+0x1a2b3c`), and by its function and line where a symbol file (`.pdb`) with line
//! tables lies beside the module: the setup puts the one of its build beside the program.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

/// How long a window may stay silent before it counts as hanging.
pub const LIMIT: Duration = Duration::from_secs(10);
/// How often the guard looks.
pub const POLL: Duration = Duration::from_secs(1);
/// The label of a hang in the error log, followed by `:` and the name of the watched part.
pub const LABEL: &str = "haenger";
/// The kind of a hang in the error log.
pub const KIND: &str = "Hänger";
/// The name of the thread of the guard.
pub const THREAD: &str = "haenger-waechter";
/// The most places read of one stack.
pub const FRAMES: usize = 48;

/// What a look of the guard found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The part stopped answering and has been silent this long.
    Stuck(Duration),
    /// The part answers again after it was silent this long.
    Back(Duration),
}

/// The state of one watched part between two looks: whether its hang was told, and how long it was silent.
#[derive(Debug, Default)]
pub struct Watch {
    told: bool,
    longest: Duration,
}

impl Watch {
    /// The look of now: `silent` is how long the part has not answered (zero when it answers). A hang is told once,
    /// when it reaches `limit`, and its end once.
    pub fn look(&mut self, silent: Duration, limit: Duration) -> Option<Event> {
        if silent >= limit {
            self.longest = self.longest.max(silent);
            if self.told {
                return None;
            }
            self.told = true;
            return Some(Event::Stuck(silent));
        }
        if !self.told {
            return None;
        }
        self.told = false;
        Some(Event::Back(std::mem::take(&mut self.longest)))
    }
}

/// How the guard asks whether a part answers.
pub trait Probe: Send {
    /// How long the part has not answered; zero while it answers. May wait up to `wait` for an answer.
    fn silent(&mut self, wait: Duration) -> Duration;
}

/// A part that tells by itself that it is alive: it calls [`Beat::beat`] whenever it gets on.
#[derive(Clone, Debug)]
pub struct Beat {
    start: Instant,
    last: Arc<AtomicU64>,
}

impl Default for Beat {
    fn default() -> Self {
        Self { start: Instant::now(), last: Arc::new(AtomicU64::new(0)) }
    }
}

impl Beat {
    /// The part gets on.
    pub fn beat(&self) {
        let now = u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX);
        self.last.store(now, Ordering::Relaxed);
    }
}

impl Probe for Beat {
    fn silent(&mut self, _wait: Duration) -> Duration {
        let last = Duration::from_millis(self.last.load(Ordering::Relaxed));
        self.start.elapsed().saturating_sub(last)
    }
}

/// The stack of one thread at the moment of a hang.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    /// The id of the thread in the system.
    pub id: u32,
    /// Its name (`main`, `haenger-waechter`, …), empty for a thread without one.
    pub name: String,
    /// Its places, innermost first: `module+0xoffset`, with the function behind it where a symbol file names it.
    pub frames: Vec<String>,
}

/// What the guard tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The watched part (`hauptfenster`).
    pub part: String,
    pub event: Event,
    /// The stacks of all threads but the guard, the watched thread first; only with [`Event::Stuck`].
    pub stacks: Vec<Stack>,
}

/// A watched part: its name, how it is asked, and its thread, whose stack comes first.
pub struct Part {
    pub name: String,
    pub probe: Box<dyn Probe>,
    pub thread: Option<u32>,
}

/// How often the guard looks and how long a part may be silent.
#[derive(Clone, Copy, Debug)]
pub struct Timing {
    pub limit: Duration,
    pub poll: Duration,
    /// Whether the places of a stack are named from the symbol file beside the program (function, file, line).
    /// Without it (a player whose setup has none, or a test that wants to see that) a place is its module and
    /// offset only; the full symbol file of the build resolves it later (`tools/haenger_zeilen.ps1`).
    pub names: bool,
}

impl Default for Timing {
    fn default() -> Self {
        Self { limit: LIMIT, poll: POLL, names: true }
    }
}

/// The running guard; dropping it ends its thread (the program keeps it for the whole run).
pub struct Guard {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Guard {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            thread.thread().unpark();
            let _ = thread.join();
        }
    }
}

/// Starts the guard of `part`; `tell` gets every [`Report`]. `None` when no thread can be started.
pub fn spawn(part: Part, timing: Timing, mut tell: impl FnMut(Report) + Send + 'static) -> Option<Guard> {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = Arc::clone(&stop);
    let Part { name, mut probe, thread } = part;
    let handle = std::thread::Builder::new()
        .name(THREAD.into())
        .spawn(move || {
            let mut watch = Watch::default();
            while !stopped.load(Ordering::Relaxed) {
                let began = Instant::now();
                let silent = probe.silent(timing.poll);
                if let Some(event) = watch.look(silent, timing.limit) {
                    let stacks =
                        if matches!(event, Event::Stuck(_)) { stacks(thread, timing.names) } else { Vec::new() };
                    tell(Report { part: name.clone(), event, stacks });
                }
                if let Some(rest) = timing.poll.checked_sub(began.elapsed()) {
                    std::thread::park_timeout(rest);
                }
            }
        })
        .ok()?;
    Some(Guard { stop, thread: Some(handle) })
}

/// The stacks of all threads of the process but the calling one, the thread `first` in front; on another system
/// than Windows on x86-64 none. With `names` each place is named from the symbol file, else it is module and offset.
pub fn stacks(first: Option<u32>, names: bool) -> Vec<Stack> {
    let mut all = imp::stacks(names);
    if let Some(first) = first
        && let Some(at) = all.iter().position(|stack| stack.id == first)
    {
        let front = all.remove(at);
        all.insert(0, front);
    }
    all
}

/// The message of a report: `Hauptfenster antwortet seit 10 s nicht` or `… antwortet wieder (nach 23 s)`.
pub fn message(report: &Report) -> String {
    match report.event {
        Event::Stuck(silent) => format!("{} antwortet seit {} s nicht", report.part, silent.as_secs()),
        Event::Back(silent) => format!("{} antwortet wieder (nach {} s)", report.part, silent.as_secs()),
    }
}

/// The trace of a report: every thread with its places, one to a line.
pub fn trace(stacks: &[Stack]) -> String {
    let mut out = String::new();
    for stack in stacks {
        let name = if stack.name.is_empty() { "ohne Namen" } else { stack.name.as_str() };
        out.push_str(&format!("Faden {name} ({}):\n", stack.id));
        if stack.frames.is_empty() {
            out.push_str("  (Stapel nicht lesbar)\n");
        }
        for frame in &stack.frames {
            out.push_str(&format!("  {frame}\n"));
        }
    }
    out
}

/// The longest name of a function in a trace: the generic ones of Rust run to many hundred characters.
pub const NAME_CHARS: usize = 160;

/// A function name of at most [`NAME_CHARS`] characters, a longer one cut with `…`.
pub fn shortened(name: &str) -> String {
    if name.chars().count() <= NAME_CHARS {
        return name.to_string();
    }
    let mut cut: String = name.chars().take(NAME_CHARS - 1).collect();
    cut.push('…');
    cut
}

/// Writes a report into the error log of the running program: a hang as an error with the stacks, its end as a
/// note.
pub fn log(report: &Report) {
    if let Some(errors) = crate::diagnostics::error_log() {
        log_into(errors, report);
    }
}

/// [`log`] into the error log `errors`; true if it was written.
pub fn log_into(errors: &crate::error_log::ErrorLog<'_>, report: &Report) -> bool {
    let label = format!("{LABEL}:{}", report.part);
    let text = message(report);
    match report.event {
        Event::Stuck(_) => {
            let trace = trace(&report.stacks);
            let problem = crate::error_log::Problem { kind: KIND, message: &text, trace: Some(&trace) };
            errors.record(&label, Some(problem), "")
        }
        Event::Back(_) => errors.record(&label, None, &text),
    }
}

/// Watches the windows of the calling thread for the rest of the run and writes every hang into the error log
/// ([`log`]). Windows only; elsewhere nothing is started.
pub fn watch_windows_of_this_thread(part: &str) {
    let Some(probe) = imp::WindowProbe::here() else { return };
    let thread = Some(probe.thread());
    let part = Part { name: part.to_string(), probe: Box::new(probe), thread };
    if let Some(guard) = spawn(part, Timing::default(), |report| log(&report)) {
        // For the whole run: the guard ends with the process.
        std::mem::forget(guard);
    }
}

/// The id of the calling thread in the system; `None` where it is not known.
pub fn this_thread() -> Option<u32> {
    imp::this_thread()
}

#[cfg(all(windows, target_arch = "x86_64"))]
mod imp {
    use std::time::{Duration, Instant};

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HMODULE, HWND, INVALID_HANDLE_VALUE, LPARAM, LocalFree};
    use windows_sys::Win32::System::Diagnostics::Debug::{
        CONTEXT, CONTEXT_FULL_AMD64, GetThreadContext, IMAGEHLP_LINEW64, RtlLookupFunctionEntry, RtlVirtualUnwind,
        SYMBOL_INFOW, SYMOPT_DEFERRED_LOADS, SYMOPT_FAIL_CRITICAL_ERRORS, SYMOPT_LOAD_LINES, SYMOPT_NO_PROMPTS,
        SYMOPT_UNDNAME, SymAddrIncludeInlineTrace, SymFromAddrW, SymFromInlineContextW, SymGetLineFromAddrW64,
        SymGetLineFromInlineContextW, SymInitializeW, SymQueryInlineTrace, SymSetOptions, UNW_FLAG_NHANDLER,
    };
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::LibraryLoader::{
        GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS, GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, GetModuleFileNameW,
        GetModuleHandleExW,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentProcessId, GetCurrentThreadId, GetThreadDescription, OpenThread, ResumeThread,
        SuspendThread, THREAD_GET_CONTEXT, THREAD_QUERY_LIMITED_INFORMATION, THREAD_SUSPEND_RESUME,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumThreadWindows, SMTO_NORMAL, SendMessageTimeoutW, WM_NULL};

    use super::{FRAMES, Probe, Stack};

    pub(super) fn this_thread() -> Option<u32> {
        // SAFETY: no arguments, no state.
        Some(unsafe { GetCurrentThreadId() })
    }

    /// Asks the windows of one thread with `WM_NULL`.
    pub(crate) struct WindowProbe {
        thread: u32,
        silent: Duration,
    }

    impl WindowProbe {
        /// The probe of the windows of the calling thread.
        pub(crate) fn here() -> Option<Self> {
            Some(Self { thread: this_thread()?, silent: Duration::ZERO })
        }

        pub(crate) fn thread(&self) -> u32 {
            self.thread
        }
    }

    unsafe extern "system" fn first_window(window: HWND, found: LPARAM) -> windows_sys::core::BOOL {
        // SAFETY: `found` is the address of the `HWND` of `window_of`, alive for the whole enumeration.
        unsafe { *(found as *mut HWND) = window };
        0
    }

    /// The first window of `thread`, `None` while it has none.
    fn window_of(thread: u32) -> Option<HWND> {
        let mut found: HWND = std::ptr::null_mut();
        // SAFETY: the callback writes only into `found`, which outlives the call.
        unsafe { EnumThreadWindows(thread, Some(first_window), &raw mut found as LPARAM) };
        (!found.is_null()).then_some(found)
    }

    impl Probe for WindowProbe {
        fn silent(&mut self, wait: Duration) -> Duration {
            let Some(window) = window_of(self.thread) else {
                self.silent = Duration::ZERO;
                return self.silent;
            };
            let began = Instant::now();
            let millis = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX).max(1);
            let mut result = 0usize;
            // SAFETY: `WM_NULL` carries nothing; the window may be gone meanwhile, which only fails the call.
            let answered = unsafe { SendMessageTimeoutW(window, WM_NULL, 0, 0, SMTO_NORMAL, millis, &raw mut result) };
            if answered == 0 {
                self.silent += began.elapsed();
            } else {
                self.silent = Duration::ZERO;
            }
            self.silent
        }
    }

    /// A `CONTEXT` in the alignment `GetThreadContext` asks for.
    #[repr(C, align(16))]
    struct Aligned(CONTEXT);

    /// The ids of the threads of this process.
    fn thread_ids() -> Vec<u32> {
        let mut ids = Vec::new();
        // SAFETY: a snapshot of the threads; closed below.
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return ids;
        }
        // SAFETY: no arguments.
        let own = unsafe { GetCurrentProcessId() };
        let mut entry = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..THREADENTRY32::default() };
        // SAFETY: `entry` has its size set, as the calls ask.
        let mut more = unsafe { Thread32First(snapshot, &raw mut entry) } != 0;
        while more {
            if entry.th32OwnerProcessID == own {
                ids.push(entry.th32ThreadID);
            }
            // SAFETY: as above.
            more = unsafe { Thread32Next(snapshot, &raw mut entry) } != 0;
        }
        // SAFETY: the snapshot of above.
        unsafe { CloseHandle(snapshot) };
        ids
    }

    /// The name of a thread (Rust names its threads there), empty without one.
    fn name_of(thread: HANDLE) -> String {
        let mut text: windows_sys::core::PWSTR = std::ptr::null_mut();
        // SAFETY: the system allocates the text; it is freed below.
        let read = unsafe { GetThreadDescription(thread, &raw mut text) };
        if read < 0 || text.is_null() {
            return String::new();
        }
        // SAFETY: a text ending in a zero, as the call gives it.
        let length = (0..).take_while(|&at| unsafe { *text.add(at) } != 0).count();
        // SAFETY: `length` characters before the zero.
        let name = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, length) });
        // SAFETY: allocated by `GetThreadDescription` with `LocalAlloc`.
        unsafe { LocalFree(text.cast()) };
        name
    }

    /// The places of a held thread into `out`; how many. Allocates nothing.
    fn unwind(thread: HANDLE, out: &mut [u64; FRAMES]) -> usize {
        // SAFETY: an all-zero `CONTEXT` is a valid value of the plain struct.
        let mut context: Aligned = unsafe { std::mem::zeroed() };
        context.0.ContextFlags = CONTEXT_FULL_AMD64;
        // SAFETY: the thread is held; the context is aligned and asks for all registers.
        if unsafe { GetThreadContext(thread, &raw mut context.0) } == 0 {
            return 0;
        }
        let mut count = 0;
        while count < FRAMES {
            let pc = context.0.Rip;
            if pc == 0 {
                break;
            }
            out[count] = pc;
            count += 1;
            let mut base = 0u64;
            // SAFETY: looks the address up in the unwind tables of the loaded modules.
            let entry = unsafe { RtlLookupFunctionEntry(pc, &raw mut base, std::ptr::null_mut()) };
            if entry.is_null() {
                // A function without a table entry keeps nothing on the stack but the return address.
                let sp = context.0.Rsp;
                if sp == 0 || !sp.is_multiple_of(8) {
                    break;
                }
                // SAFETY: the stack of a held thread of this process; its pointer is aligned and not null.
                context.0.Rip = unsafe { *(sp as *const u64) };
                context.0.Rsp = sp + 8;
            } else {
                let mut data = std::ptr::null_mut();
                let mut frame = 0u64;
                // SAFETY: unwinds one call with the table entry found for `pc` in the module at `base`.
                unsafe {
                    RtlVirtualUnwind(
                        UNW_FLAG_NHANDLER,
                        base,
                        pc,
                        entry,
                        &raw mut context.0,
                        &raw mut data,
                        &raw mut frame,
                        std::ptr::null_mut(),
                    )
                };
            }
        }
        count
    }

    /// The symbols of the process: set up once, from the folder of the program only (never a symbol server).
    fn symbols_ready() -> bool {
        static READY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *READY.get_or_init(|| {
            let folder = std::env::current_exe().ok().and_then(|exe| exe.parent().map(std::path::Path::to_path_buf));
            let Some(folder) = folder else { return false };
            let wide: Vec<u16> = folder.as_os_str().encode_wide_zero();
            // SAFETY: plain options; the search path ends in a zero and lives through the call.
            unsafe {
                SymSetOptions(
                    SYMOPT_UNDNAME
                        | SYMOPT_DEFERRED_LOADS
                        | SYMOPT_LOAD_LINES
                        | SYMOPT_FAIL_CRITICAL_ERRORS
                        | SYMOPT_NO_PROMPTS,
                );
                SymInitializeW(GetCurrentProcess(), wide.as_ptr(), 1) != 0
            }
        })
    }

    trait WideZero {
        fn encode_wide_zero(&self) -> Vec<u16>;
    }

    impl WideZero for std::ffi::OsStr {
        fn encode_wide_zero(&self) -> Vec<u16> {
            use std::os::windows::ffi::OsStrExt;
            self.encode_wide().chain(std::iter::once(0)).collect()
        }
    }

    /// The places of one address of a stack, the innermost first: one per function the compiler put into the one at
    /// `pc` (marked `[eingebettet]`, a release build does that often), then the function at `pc` itself. Each is
    /// `versekit.exe+0x1a2b3c`, with `  function+0x12` where the symbols name it and ` (file.rs:42)` where they hold
    /// lines. `returns`: `pc` is the address a call returns to, whose line is the one of the call before it.
    fn places(pc: u64, returns: bool, names: bool) -> Vec<String> {
        let at = if returns { pc.saturating_sub(1) } else { pc };
        let module = module_of(pc);
        if !names {
            // Without the symbol file only where it is: module and offset.
            return vec![module];
        }
        let mut out = Vec::new();
        for context in inline_contexts(at) {
            let mut text = module.clone();
            if let Some(function) = function_of(pc, Some(context)) {
                text.push_str("  ");
                text.push_str(&function);
            }
            if let Some(line) = line_of(at, Some(context)) {
                text.push_str(&format!(" ({line})"));
            }
            text.push_str("  [eingebettet]");
            out.push(text);
        }
        let mut text = module;
        if let Some(function) = function_of(pc, None) {
            text.push_str("  ");
            text.push_str(&function);
        }
        if let Some(line) = line_of(at, None) {
            text.push_str(&format!(" ({line})"));
        }
        out.push(text);
        out
    }

    /// `versekit.exe+0x1a2b3c`: the module of `pc` and the offset into it; the bare address outside any module.
    fn module_of(pc: u64) -> String {
        let mut module: HMODULE = std::ptr::null_mut();
        let flags = GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT;
        // SAFETY: with FROM_ADDRESS the "name" is an address inside a module; the count of the module stays.
        let found = unsafe { GetModuleHandleExW(flags, pc as usize as *const u16, &raw mut module) } != 0;
        if !found {
            return format!("{pc:#x}");
        }
        let mut buffer = [0u16; 260];
        // SAFETY: the buffer and its length.
        let length = unsafe { GetModuleFileNameW(module, buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
        let path = String::from_utf16_lossy(&buffer[..length.min(buffer.len())]);
        let file = path.rsplit(['\\', '/']).next().unwrap_or_default().to_string();
        format!("{file}+{:#x}", pc - module as u64)
    }

    /// The inline contexts of the functions the compiler put into the one at `at`, the innermost first; none
    /// without symbols or without such functions.
    fn inline_contexts(at: u64) -> Vec<u32> {
        if !symbols_ready() {
            return Vec::new();
        }
        // SAFETY: asks the symbols of this process about one address.
        let count = unsafe { SymAddrIncludeInlineTrace(GetCurrentProcess(), at) };
        if count == 0 {
            return Vec::new();
        }
        let (mut context, mut index) = (0u32, 0u32);
        // SAFETY: as above; both outputs are plain numbers.
        let found =
            unsafe { SymQueryInlineTrace(GetCurrentProcess(), at, 0, at, at, &raw mut context, &raw mut index) } != 0;
        if !found {
            return Vec::new();
        }
        (0..count.min(16)).map(|n| context + n).collect()
    }

    /// `file.rs:42` of the address `pc` (in the function of the inline `context`, else the one at `pc`), where the
    /// symbols hold lines (a symbol file with line tables).
    fn line_of(pc: u64, context: Option<u32>) -> Option<String> {
        if !symbols_ready() {
            return None;
        }
        let mut line = IMAGEHLP_LINEW64 { SizeOfStruct: size_of::<IMAGEHLP_LINEW64>() as u32, ..Default::default() };
        let mut distance = 0u32;
        // SAFETY: no arguments; the pseudo handle of this process.
        let process = unsafe { GetCurrentProcess() };
        // SAFETY: the struct has its size set; the system fills it with a file name it keeps itself.
        let found = match context {
            Some(context) => unsafe {
                SymGetLineFromInlineContextW(process, pc, context, 0, &raw mut distance, &raw mut line)
            },
            None => unsafe { SymGetLineFromAddrW64(process, pc, &raw mut distance, &raw mut line) },
        } != 0;
        if !found || line.FileName.is_null() {
            return None;
        }
        // SAFETY: a text ending in a zero, owned by dbghelp, read at once.
        let length = (0..).take_while(|&at| unsafe { *line.FileName.add(at) } != 0).count();
        // SAFETY: `length` characters before the zero.
        let path = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(line.FileName, length) });
        let file = path.rsplit(['\\', '/']).next().unwrap_or_default();
        Some(format!("{file}:{}", line.LineNumber))
    }

    /// The function at `pc` (of the inline `context`, else the one at `pc`) and the distance into it, where the
    /// symbols know it.
    fn function_of(pc: u64, context: Option<u32>) -> Option<String> {
        if !symbols_ready() {
            return None;
        }
        const NAME: usize = 512;
        #[repr(C)]
        struct Buffer {
            info: SYMBOL_INFOW,
            rest: [u16; NAME],
        }
        // SAFETY: plain data, zero is valid.
        let mut buffer: Buffer = unsafe { std::mem::zeroed() };
        buffer.info.SizeOfStruct = size_of::<SYMBOL_INFOW>() as u32;
        buffer.info.MaxNameLen = NAME as u32;
        let mut distance = 0u64;
        // SAFETY: no arguments; the pseudo handle of this process.
        let process = unsafe { GetCurrentProcess() };
        // SAFETY: the buffer holds the struct and `NAME` more characters, as `MaxNameLen` says.
        let found = match context {
            Some(context) => unsafe {
                SymFromInlineContextW(process, pc, context, &raw mut distance, &raw mut buffer.info)
            },
            None => unsafe { SymFromAddrW(process, pc, &raw mut distance, &raw mut buffer.info) },
        } != 0;
        if !found {
            return None;
        }
        let length = (buffer.info.NameLen as usize).min(NAME);
        // SAFETY: `Name` starts the characters that run on into `rest`; `length` of them were written.
        let name = unsafe { std::slice::from_raw_parts(buffer.info.Name.as_ptr(), length) };
        Some(format!("{}+{distance:#x}", super::shortened(&String::from_utf16_lossy(name))))
    }

    pub(super) fn stacks(names: bool) -> Vec<Stack> {
        // SAFETY: no arguments.
        let own = unsafe { GetCurrentThreadId() };
        let mut out = Vec::new();
        for id in thread_ids().into_iter().filter(|&id| id != own) {
            let rights = THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_LIMITED_INFORMATION;
            // SAFETY: opens a thread of this process; closed below.
            let thread = unsafe { OpenThread(rights, 0, id) };
            if thread.is_null() {
                continue;
            }
            let name = name_of(thread);
            let mut places = [0u64; FRAMES];
            // SAFETY: held only for the reading of its registers and stack; nothing is allocated meanwhile.
            let count = if unsafe { SuspendThread(thread) } == u32::MAX {
                0
            } else {
                let count = unwind(thread, &mut places);
                // SAFETY: the thread held above.
                unsafe { ResumeThread(thread) };
                count
            };
            // SAFETY: the handle opened above.
            unsafe { CloseHandle(thread) };
            let frames =
                places[..count].iter().enumerate().flat_map(|(at, &pc)| self::places(pc, at > 0, names)).collect();
            out.push(Stack { id, name, frames });
        }
        out
    }
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
mod imp {
    use std::time::Duration;

    use super::{Probe, Stack};

    pub(super) fn this_thread() -> Option<u32> {
        None
    }

    /// No window can be asked here: the guard is not started.
    pub(crate) struct WindowProbe;

    impl WindowProbe {
        pub(crate) fn here() -> Option<Self> {
            None
        }

        pub(crate) fn thread(&self) -> u32 {
            0
        }
    }

    impl Probe for WindowProbe {
        fn silent(&mut self, _wait: Duration) -> Duration {
            Duration::ZERO
        }
    }

    pub(super) fn stacks(_names: bool) -> Vec<Stack> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;

    use super::*;

    const SHORT: Duration = Duration::from_millis(300);

    #[test]
    fn a_hang_is_told_once_and_its_end_once() {
        let mut watch = Watch::default();
        let s = Duration::from_secs;
        assert_eq!(watch.look(s(0), LIMIT), None);
        assert_eq!(watch.look(s(9), LIMIT), None, "not yet");
        assert_eq!(watch.look(s(10), LIMIT), Some(Event::Stuck(s(10))));
        assert_eq!(watch.look(s(11), LIMIT), None, "not every second");
        assert_eq!(watch.look(s(40), LIMIT), None);
        assert_eq!(watch.look(s(0), LIMIT), Some(Event::Back(s(40))), "the end with the longest silence");
        assert_eq!(watch.look(s(0), LIMIT), None);
        assert_eq!(watch.look(s(12), LIMIT), Some(Event::Stuck(s(12))), "the next hang is told anew");
    }

    #[test]
    fn the_report_reads_as_a_message_and_a_trace() {
        let stuck = Report {
            part: "hauptfenster".into(),
            event: Event::Stuck(Duration::from_secs(10)),
            stacks: vec![
                Stack { id: 7, name: "main".into(), frames: vec!["versekit.exe+0x10  a::b+0x4".into()] },
                Stack { id: 9, name: String::new(), frames: Vec::new() },
            ],
        };
        assert_eq!(message(&stuck), "hauptfenster antwortet seit 10 s nicht");
        assert_eq!(
            trace(&stuck.stacks),
            "Faden main (7):\n  versekit.exe+0x10  a::b+0x4\nFaden ohne Namen (9):\n  (Stapel nicht lesbar)\n"
        );
        let back = Report { event: Event::Back(Duration::from_secs(23)), stacks: Vec::new(), ..stuck };
        assert_eq!(message(&back), "hauptfenster antwortet wieder (nach 23 s)");
        assert_eq!(shortened("a::b"), "a::b");
        let long = shortened(&"x".repeat(400));
        assert_eq!((long.chars().count(), long.ends_with('…')), (NAME_CHARS, true));
    }

    /// The artificial hang: a thread that sleeps longer than the limit stands for a frozen window; what the guard told
    /// (with its stacks `names` or not).
    fn artificial_hang(names: bool) -> Vec<Report> {
        // One at a time: the stacks hold every thread of the process, also the guard of another test.
        static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
        let _one = ONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let beat = Beat::default();
        let (id_tx, id_rx) = mpsc::channel();
        let (go_tx, go_rx) = mpsc::channel::<()>();
        let (resume_tx, resume_rx) = mpsc::channel::<()>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        // How long the test waits for the guard before it fails: a bound, never part of the sequence.
        let bound = Duration::from_secs(120);
        let worker = {
            let beat = beat.clone();
            std::thread::Builder::new()
                .name("test-haenger".into())
                .spawn(move || {
                    beat.beat();
                    id_tx.send(this_thread()).unwrap();
                    go_rx.recv().unwrap();
                    // The artificial hang: no beat until the guard has told the hang.
                    while resume_rx.try_recv().is_err() {
                        std::thread::sleep(SHORT / 10);
                    }
                    // Alive again: beats until the guard has told the end.
                    while stop_rx.try_recv().is_err() {
                        beat.beat();
                        std::thread::sleep(SHORT / 10);
                    }
                })
                .unwrap()
        };
        let thread = id_rx.recv().unwrap();
        let (tx, rx) = mpsc::channel();
        let part = Part { name: "testteil".into(), probe: Box::new(beat), thread };
        let guard = spawn(part, Timing { limit: SHORT, poll: SHORT / 6, names }, move |report| {
            let _ = tx.send(report);
        })
        .unwrap();
        go_tx.send(()).unwrap();
        // The sequence follows what the guard tells, not the clock: the hang first (the thread still sleeps while
        // its stacks are taken), then the thread beats again, then the end.
        let mut reports = vec![rx.recv_timeout(bound).expect("the guard tells the hang")];
        resume_tx.send(()).unwrap();
        reports.push(rx.recv_timeout(bound).expect("the guard tells the end"));
        stop_tx.send(()).unwrap();
        worker.join().unwrap();
        drop(guard);
        reports.extend(rx.try_iter());
        reports
    }

    /// Without the symbol file (a setup without it, or a report of a player) a place is the module and the offset
    /// only: no function, no file, no line, nothing marked as inline. The full symbol file of the build resolves
    /// it later.
    #[test]
    fn without_the_names_a_stack_has_only_modules_and_offsets() {
        let reports = artificial_hang(false);
        assert_eq!(reports.len(), 2, "{reports:?}");
        if cfg!(all(windows, target_arch = "x86_64")) {
            let first = &reports[0].stacks[0];
            assert_eq!(first.name, "test-haenger");
            assert!(first.frames.len() >= 3, "{first:?}");
            let bare = |frame: &String| frame.contains("+0x") && !frame.contains("  ") && !frame.contains('(');
            assert!(first.frames.iter().all(bare), "only addresses: {first:?}");
        }
    }

    /// A thread that sleeps longer than the limit stands for a frozen window: the guard tells the hang once, with
    /// the stack of that thread in front (on Windows), and its end once.
    #[test]
    fn an_artificial_hang_is_told_once_with_the_stack_of_the_sleeping_thread() {
        let reports = artificial_hang(true);
        let events: Vec<bool> = reports.iter().map(|r| matches!(r.event, Event::Stuck(_))).collect();
        assert_eq!(events, [true, false], "one hang, one end: {reports:?}");
        let stacks = &reports[0].stacks;
        if cfg!(all(windows, target_arch = "x86_64")) {
            let first = &stacks[0];
            assert_eq!(first.name, "test-haenger", "the watched thread first: {stacks:?}");
            assert!(first.frames.len() >= 3, "{first:?}");
            assert!(first.frames.iter().all(|f| f.contains("+0x")), "module and offset: {first:?}");
            let sleeps =
                first.frames.iter().any(|f| f.to_lowercase().contains("sleep") || f.contains("DelayExecution"));
            assert!(sleeps, "the place where it sleeps is named: {first:?}");
            // With line tables in the symbol file (the builds of this workspace): the line of this test, where the
            // thread sleeps.
            assert!(first.frames.iter().any(|f| f.contains("(hang_guard.rs:")), "the line is named: {first:?}");
            assert!(stacks.iter().all(|s| s.name != THREAD), "the guard leaves itself out");
            assert!(trace(stacks).starts_with("Faden test-haenger ("));
        } else {
            assert!(stacks.is_empty());
        }

        // Into the error log: the hang as an error with the stacks, its end as a note.
        let dir = crate::testdir::Dir::new("haenger-protokoll");
        let home = dir.path().to_string_lossy().into_owned();
        let vars =
            [(crate::envvars::ENV_HOME, home.as_str()), ("HOME", "/home/spieler"), ("USERPROFILE", "/home/spieler")];
        let paths = crate::paths::Paths::new(crate::paths::Host::new(crate::pypath::Flavor::native(), &vars, "/"));
        let errors = crate::error_log::ErrorLog::new(&paths, "5.9.0");
        assert!(reports.iter().all(|report| log_into(&errors, report)));
        let text = |entry: &crate::jsonio::Value, key: &str| {
            entry.get(key).and_then(|v| v.as_str()).unwrap_or_default().to_string()
        };
        let latest = errors.latest(2);
        let (back, stuck) = (&latest[0], &latest[1]);
        assert_eq!(text(stuck, "stelle"), "haenger:testteil");
        assert_eq!(text(stuck, "art"), KIND);
        assert!(text(stuck, "meldung").starts_with("testteil antwortet seit "), "{stuck:?}");
        assert_eq!(text(stuck, "fassung"), "5.9.0");
        assert!(!text(stuck, "zeit").is_empty());
        if cfg!(all(windows, target_arch = "x86_64")) {
            assert!(text(stuck, "spur").starts_with("Faden test-haenger ("), "{stuck:?}");
        }
        assert_eq!(text(back, "art"), "Hinweis");
        assert!(text(back, "meldung").starts_with("testteil antwortet wieder (nach "), "{back:?}");
        assert_eq!(errors.unseen(), 1, "the hang counts for the button that reports errors, its end does not");
    }
}
