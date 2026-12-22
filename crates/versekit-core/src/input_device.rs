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

//! The sticks the system sees now (`input_device.py` of 4.12): the third view on the same devices, next to the
//! log (what the game saw last) and the binding (which number the binding means).
//!
//! ⭐ **The id of the game is the id of the device.** Star Citizen names its devices like
//! `{03F33344-0000-0000-0000-504944564944}`: `504944564944` is `PIDVID` in ASCII, and in front of it stand the
//! product and the vendor number, four hex digits each. Linux gives the same numbers in
//! `/sys/class/input/js0/device/id/`, Windows in the Raw Input list. So a pressed button can be given to the
//! right device in the `actionmaps.xml` without comparing names and without guessing.
//!
//! ⚠ With two **identical** sticks vendor and product are the same; then the match stays open and the page has
//! to ask instead of guessing.
//!
//! ⛔ **The list is not made over `winmm`.** `joyGetDevCapsW` for every one of the 16 places, asked every three
//! seconds, can bring down a Windows with a HOTAS setup (heap damage in the driver path, code `0xc0000374`; no
//! `try` helps). `GetRawInputDeviceList` only asks the list of the system and speaks to no joystick driver. The
//! name comes from a short opening of the device (`HidD_GetProductString`), **once per device**, then it is
//! remembered.
//!
//! ⚠ `joyGetPosEx` is no safe way either: it runs DirectInput in the process, which searches the devices again
//! for empty slots (`SetupDiEnumDeviceInterfaces`) and can overrun its own heap block there (`0xc0000374`), and it
//! knows only 32 buttons and no pedals. The wait for a press (`wait`, while the binding window of the main window is
//! open) follows the sticks by Raw Input as well ([`crate::stick_input`]): every button, the hats and the axes.
//!
//! ⚠ This is **not** the number the game uses. The order of the system and the order of the game are two
//! things (the same stick was `js0` on Linux and `js2` in the game). Both are joined over the id.

/// The id the game writes: product, vendor, then "PIDVID".
const ID_PATTERN_TAIL: &str = "-0000-0000-0000-504944564944";

/// A joystick as the system lists it.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct SystemDevice {
    /// `/dev/input/js0` or the device path of Windows (`\\?\HID#VID_…`).
    pub path: String,
    pub name: String,
    /// The id of the game; empty where it could not be read.
    pub id: String,
}

/// The id the game uses, from vendor and product number.
pub fn ident_from_ids(vendor: u64, product: u64) -> String {
    format!("{product:04X}{vendor:04X}{ID_PATTERN_TAIL}")
}

/// Vendor and product from an id of the game (`{A2210738-0000-0000-0000-504944564944}` gives `0x0738`,
/// `0xA221`); `None` for an id of another form.
pub fn ids_from_ident(id: &str) -> Option<(u16, u16)> {
    let upper = id.trim().trim_start_matches('{').trim_end_matches('}').to_uppercase();
    let head = upper.strip_suffix(ID_PATTERN_TAIL)?;
    if head.len() != 8 || !head.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let product = u16::from_str_radix(&head[..4], 16).ok()?;
    let vendor = u16::from_str_radix(&head[4..], 16).ok()?;
    Some((vendor, product))
}

/// The usages of usage page 0x01 ("Generic Desktop") that count as a device for a game: joystick, game pad,
/// multi-axis device.
pub const GAME_USAGES: [u16; 3] = [0x04, 0x05, 0x08];

/// Does a function block with this usage page and usage count as a stick, and so stand in [`devices`]?
pub fn counts_as_stick(page: u16, usage: u16) -> bool {
    page == 0x01 && GAME_USAGES.contains(&usage)
}

/// One function block of a HID device as the system lists it, whether it counts as a stick or not.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct HidBlock {
    pub name: String,
    pub vendor: u16,
    pub product: u16,
    pub page: u16,
    pub usage: u16,
}

/// Every function block of every HID device connected now, sticks and others; `None` where the system tells no
/// usages (every system but Windows).
pub fn hid_blocks() -> Option<Vec<HidBlock>> {
    platform_hid_blocks()
}

#[cfg(windows)]
fn platform_hid_blocks() -> Option<Vec<HidBlock>> {
    Some(raw::hid_blocks())
}

#[cfg(not(windows))]
fn platform_hid_blocks() -> Option<Vec<HidBlock>> {
    None
}

/// The joysticks that are connected now, on both systems the same. Empty on a system without a joystick, where
/// the question cannot be asked (other systems) or fails.
pub fn devices() -> Vec<SystemDevice> {
    platform_devices()
}

/// The joysticks of a Linux system with the given folders (`/sys/class/input`, `/dev/input`): the folder of the
/// kernel tells the numbers, the second one whether the device file is there.
pub fn linux_devices_in(sys: &std::path::Path, dev: &std::path::Path) -> Vec<SystemDevice> {
    let Ok(entries) = std::fs::read_dir(sys) else { return Vec::new() };
    let mut names: Vec<String> =
        entries.filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| n.starts_with("js")).collect();
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let device_file = dev.join(&name);
        if !device_file.exists() {
            continue;
        }
        let read = |field: &str| std::fs::read(sys.join(&name).join(field)).ok();
        let text = |field: &str| read(field).map(|b| crate::text::py_strip(&String::from_utf8_lossy(&b)).to_string());
        let number = |field: &str| u64::from_str_radix(text(field)?.trim_start_matches("0x"), 16).ok();
        let id = match (number("device/id/vendor"), number("device/id/product")) {
            (Some(vendor), Some(product)) => ident_from_ids(vendor, product),
            _ => String::new(),
        };
        out.push(SystemDevice {
            path: device_file.to_string_lossy().into_owned(),
            name: text("device/name").unwrap_or_default(),
            id,
        });
    }
    out
}

/// The game devices of a Linux system as `/proc/bus/input/devices` lists them: those with a joystick handler (`js0`)
/// and those that only have an event file but report axes and the buttons of a joystick or game pad. Only for the
/// report: nothing is read from them, and the path is the file the system names.
pub fn linux_devices_from_proc(text: &str) -> Vec<SystemDevice> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let (mut vendor, mut product, mut name, mut handlers) = (None, None, String::new(), String::new());
        let (mut axes, mut keys) = (false, String::new());
        for line in block.lines() {
            let line = line.trim();
            if let Some(ids) = line.strip_prefix("I:") {
                let field = |key: &str| {
                    let rest = ids.split(key).nth(1)?;
                    u64::from_str_radix(rest.split_whitespace().next()?, 16).ok()
                };
                vendor = field("Vendor=");
                product = field("Product=");
            } else if let Some(rest) = line.strip_prefix("N: Name=") {
                name = rest.trim().trim_matches('"').to_string();
            } else if let Some(rest) = line.strip_prefix("H: Handlers=") {
                handlers = rest.to_string();
            } else if let Some(rest) = line.strip_prefix("B: ABS=") {
                axes = rest.split_whitespace().any(|word| !word.trim_start_matches('0').is_empty());
            } else if let Some(rest) = line.strip_prefix("B: KEY=") {
                keys = rest.to_string();
            }
        }
        let words: Vec<&str> = handlers.split_whitespace().collect();
        let joystick = words.iter().find(|w| w.starts_with("js") && w[2..].chars().all(|c| c.is_ascii_digit()));
        let event = words.iter().find(|w| w.starts_with("event"));
        let has_buttons = has_stick_buttons(&keys);
        let handler = match (joystick, event) {
            (Some(js), _) => Some(("js", *js)),
            (None, Some(event)) if axes && has_buttons => Some(("event", *event)),
            _ => None,
        };
        let (Some((_, handler)), Some(vendor), Some(product)) = (handler, vendor, product) else { continue };
        out.push(SystemDevice { path: format!("/dev/input/{handler}"), name, id: ident_from_ids(vendor, product) });
    }
    out
}

/// Does the key bit map of `/proc/bus/input/devices` (hex words, the highest first) name a button of a joystick
/// (`BTN_JOYSTICK` 0x120 and the 15 after it) or of a game pad (`BTN_GAMEPAD` 0x130 and on)?
fn has_stick_buttons(keys: &str) -> bool {
    let words: Vec<u64> = keys.split_whitespace().filter_map(|w| u64::from_str_radix(w, 16).ok()).collect();
    (0x120_usize..0x140).any(|bit| {
        let from_right = bit / 64;
        words.len().checked_sub(from_right + 1).and_then(|at| words.get(at)).is_some_and(|w| w >> (bit % 64) & 1 == 1)
    })
}

/// The devices the section of the report names: the joysticks of [`devices`] and the game devices that only the list
/// of the system names (a stick without the joystick module of the kernel has an event file only), each id once.
pub fn devices_for_report() -> Vec<SystemDevice> {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut list = devices();
    #[cfg(unix)]
    if let Ok(text) = std::fs::read_to_string("/proc/bus/input/devices") {
        for device in linux_devices_from_proc(&text) {
            if !list.iter().any(|known| !known.id.is_empty() && known.id == device.id) {
                list.push(device);
            }
        }
    }
    list
}

// ------------------------------------------------------------ waiting for a press

/// What a stick reported when the player pressed something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pressed {
    /// The id of the device (as the game writes it).
    pub id: String,
    /// The input without the prefix: `button10`, `x`.
    pub input: String,
    /// The name of the device.
    pub name: String,
}

/// From this movement of an axis (range −32767 to 32767) on an axis counts as moved. High on purpose: a stick
/// seldom rests on exactly zero, and a shaky axis must not trigger a binding.
pub const AXIS_THRESHOLD: i32 = 24_000;

/// The usual order of the axes as DirectInput reports them. ⚠ An **assumption**, no measurement: which axis the
/// game calls `x` depends on the driver. So the page shows a detected axis and lets the player confirm it
/// instead of setting it quietly.
const AXES: [&str; 8] = ["x", "y", "z", "rotx", "roty", "rotz", "slider1", "slider2"];

/// The name of the axis with this number, if there is one.
pub fn axis_name(number: usize) -> Option<&'static str> {
    AXES.get(number).copied()
}

/// What an event of the joystick protocol of Linux (`/dev/input/js*`: four bytes of time, two of value, one of
/// kind, one of number) says, if it says a press: the input name. The events right after opening carry the init
/// bit and only describe the state: they are no press.
///
/// ⚠ Star Citizen counts buttons from **one**, Linux from zero. Without the plus every binding sits one button
/// off, and that is noticed only in the game.
pub fn linux_event(raw: [u8; 8]) -> Option<String> {
    const BUTTON: u8 = 0x01;
    const AXIS: u8 = 0x02;
    const INIT: u8 = 0x80;
    let value = i16::from_le_bytes([raw[4], raw[5]]);
    let (kind, number) = (raw[6], raw[7]);
    if kind & INIT != 0 {
        return None;
    }
    if kind & BUTTON != 0 && value != 0 {
        return Some(format!("button{}", u32::from(number) + 1));
    }
    if kind & AXIS != 0 && i32::from(value).abs() >= AXIS_THRESHOLD {
        return axis_name(usize::from(number)).map(str::to_string);
    }
    None
}

/// What the line to bind takes: a button (or a hat direction), an axis, or it is not known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Want {
    Button,
    Axis,
    #[default]
    Unknown,
}

/// Is this input (without the prefix) an axis (`x`, `rotz`, `slider1`)?
pub fn is_axis_input(input: &str) -> bool {
    AXES.contains(&input)
}

/// The input without the prefix of the device: `js1_button5` is `button5`.
fn plain_input(text: &str) -> &str {
    let text = text.trim();
    match text.strip_prefix("js").and_then(|rest| rest.split_once('_')) {
        Some((number, plain)) if !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()) => plain,
        _ => text,
    }
}

impl Want {
    /// What an action takes, by the input of the factory setting (`js1_x`) first, then by the input the line has
    /// now (`button5`). Never by the name of the action. `Unknown` where neither says.
    pub fn of(factory: Option<&str>, current: Option<&str>) -> Want {
        for text in [factory, current].into_iter().flatten() {
            let plain = plain_input(text);
            if plain.starts_with("button") || plain.starts_with("hat") {
                return Want::Button;
            }
            if is_axis_input(plain) {
                return Want::Axis;
            }
        }
        Want::Unknown
    }
}

/// How long an axis moves alone before it counts when no button comes (a button pressed on a stick moves the
/// stick a little, and a trigger with two stages reports an axis before the button).
pub const AXIS_SETTLE_MS: u64 = 300;

/// The travel of an axis from its rest that counts (half of the scale `0..=65535` of [`crate::stick_input`]).
pub const AXIS_MIN_TRAVEL: u32 = 32_768;

/// Chooses among the inputs that come while the page waits, by what the line takes ([`Want`]): a button or a hat
/// direction counts at once (not for an axis line); an axis counts only for a line that takes one, or where it is
/// not known what the line takes and no button came within [`AXIS_SETTLE_MS`] while the axis moved at least
/// [`AXIS_MIN_TRAVEL`]; of several axes the one with the most travel.
#[derive(Debug)]
pub struct Picker {
    want: Want,
    first_axis_ms: Option<u64>,
    axes: Vec<(Pressed, u32)>,
}

impl Picker {
    pub fn new(want: Want) -> Picker {
        Picker { want, first_axis_ms: None, axes: Vec::new() }
    }

    /// Takes one input at `at_ms` (since the wait began) with its `travel`; gives the press where it counts at once.
    pub fn feed(&mut self, at_ms: u64, pressed: Pressed, travel: u32) -> Option<Pressed> {
        if !is_axis_input(&pressed.input) {
            return (self.want != Want::Axis).then_some(pressed);
        }
        if self.want == Want::Button {
            return None;
        }
        self.first_axis_ms.get_or_insert(at_ms);
        match self.axes.iter_mut().find(|(seen, _)| seen.id == pressed.id && seen.input == pressed.input) {
            Some((_, most)) => *most = (*most).max(travel),
            None => self.axes.push((pressed, travel)),
        }
        None
    }

    /// The axis that counts at `now_ms`, if one does.
    pub fn settled(&self, now_ms: u64) -> Option<Pressed> {
        let first = self.first_axis_ms?;
        if now_ms < first + AXIS_SETTLE_MS {
            return None;
        }
        let (best, travel) = self.axes.iter().max_by_key(|(_, travel)| *travel)?;
        (*travel >= AXIS_MIN_TRAVEL).then(|| best.clone())
    }
}

/// Can a press be waited for at all on this system?
pub fn available() -> bool {
    platform_available()
}

/// Is a stick connected that a listener could follow? Asks only the list of the system, never winmm.
pub fn sticks_present() -> bool {
    !devices().is_empty()
}

/// Usage page, usage, vendor and product of the HID device behind a Raw Input handle (Windows).
#[cfg(windows)]
pub(crate) fn hid_info_of(handle: windows_sys::Win32::Foundation::HANDLE) -> Option<(u16, u16, u16, u16)> {
    raw::hid_info(handle)
}

/// Hands every press of a stick to `send` in a thread of its own until `stopped` says so or `send` fails
/// (systems other than Windows: the event files of the sticks). The thread opens the devices only for the short
/// waits.
#[cfg(not(windows))]
pub fn follow_presses(
    stopped: impl Fn() -> bool + Send + 'static,
    send: impl Fn(Pressed) -> bool + Send + 'static,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("stick-presses".into()).spawn(move || {
        while !stopped() {
            match platform_wait(0.6, &stopped, Want::Unknown) {
                Some(pressed) => {
                    if !send(pressed) {
                        break;
                    }
                }
                None => std::thread::sleep(std::time::Duration::from_millis(40)),
            }
        }
    })
}

/// Waits for the next press of a stick, at most `seconds`. `stop` says when to give up earlier (the window was
/// closed). **Blocks:** belongs in a thread of its own, never in the one of the surface.
///
/// ⚠ Read only while the player explicitly waits for a press, and for a few seconds at most: a tool that reads
/// input devices all the time is what one does not want from an overlay. Keyboard and mouse are not read here
/// at all: the window of the program catches them itself while it has the focus.
pub fn wait(seconds: f64, stop: &dyn Fn() -> bool) -> Option<Pressed> {
    platform_wait(seconds, stop, Want::Unknown)
}

/// As [`wait`], for a line that takes `want` ([`Picker`] says which input counts).
pub fn wait_for(seconds: f64, stop: &dyn Fn() -> bool, want: Want) -> Option<Pressed> {
    platform_wait(seconds, stop, want)
}

/// The key of the number block in the `lParam` of a key message of Windows (`WM_KEYDOWN`), by the name the game
/// gives it (`np_5`, `np_enter`); `None` for any other key and for the repeat of a key held down.
///
/// The scan code tells the number block from the row of figures and from the arrows, whatever the layout and
/// whatever Num Lock says: `0x47` is `np_7`, the same code as an extended key is Home.
pub fn number_block_key(lparam: isize) -> Option<&'static str> {
    // Bit 30: the key was down before the message (a repeat).
    if lparam & (1 << 30) != 0 {
        return None;
    }
    let scan = u16::try_from((lparam >> 16) & 0xFF).unwrap_or(0);
    let extended = lparam & (1 << 24) != 0;
    crate::game_keys::name_of(crate::game_keys::Key { scan, extended }).filter(|name| name.starts_with("np_"))
}

/// Notes the keys of the number block pressed in the window that is active on the calling thread, while it lives.
/// The toolkit gives the number block the names of the row of figures; the messages of the own window still carry
/// the scan code. Only the own window is seen, nothing all over the system. Windows only: elsewhere
/// [`NumberBlockTap::start`] gives `None`.
#[derive(Debug)]
pub struct NumberBlockTap {
    #[cfg(windows)]
    hwnd: isize,
}

impl NumberBlockTap {
    /// Starts on the active window of the calling thread; `None` where there is none or the system says no.
    pub fn start() -> Option<NumberBlockTap> {
        tap::start()
    }

    /// The keys pressed since the last call, oldest first.
    pub fn take(&self) -> Vec<&'static str> {
        tap::take()
    }
}

#[cfg(not(windows))]
mod tap {
    use super::NumberBlockTap;

    pub(super) fn start() -> Option<NumberBlockTap> {
        None
    }

    pub(super) fn take() -> Vec<&'static str> {
        Vec::new()
    }
}

#[cfg(windows)]
impl Drop for NumberBlockTap {
    fn drop(&mut self) {
        tap::stop(self.hwnd);
    }
}

#[cfg(windows)]
mod tap {
    use std::sync::Mutex;

    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
    use windows_sys::Win32::UI::WindowsAndMessaging::{WM_KEYDOWN, WM_NCDESTROY, WM_SYSKEYDOWN};

    use super::{NumberBlockTap, number_block_key};

    const SUBCLASS_ID: usize = 0x5645_4E42;
    /// The most keys kept between two calls of `take`.
    const TAP_LIMIT: usize = 32;

    pub(super) fn start() -> Option<NumberBlockTap> {
        // SAFETY: a function without arguments.
        let hwnd = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow() } as isize;
        start_on(hwnd)
    }

    /// The keys noted by the hook and not yet taken.
    static PRESSED: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

    unsafe extern "system" fn subclass_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        if (msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN)
            && let Some(name) = number_block_key(lparam)
            && let Ok(mut pressed) = PRESSED.lock()
            && pressed.len() < TAP_LIMIT
        {
            pressed.push(name);
        }
        if msg == WM_NCDESTROY {
            // SAFETY: the window goes away: the hook goes with it.
            unsafe { RemoveWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID) };
        }
        // SAFETY: passes the message on as received.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }

    pub(super) fn start_on(hwnd: isize) -> Option<NumberBlockTap> {
        if hwnd == 0 {
            return None;
        }
        take();
        // SAFETY: the handle is a window of the calling thread; the hook only reads the message and passes it on.
        let ok = unsafe { SetWindowSubclass(hwnd as HWND, Some(subclass_proc), SUBCLASS_ID, 0) } != 0;
        ok.then_some(NumberBlockTap { hwnd })
    }

    pub(super) fn take() -> Vec<&'static str> {
        PRESSED.lock().map(|mut pressed| std::mem::take(&mut *pressed)).unwrap_or_default()
    }

    pub(super) fn stop(hwnd: isize) {
        // SAFETY: removes the hook set in `start_on`; a window that is gone already makes the call fail, nothing more.
        unsafe { RemoveWindowSubclass(hwnd as HWND, Some(subclass_proc), SUBCLASS_ID) };
        take();
    }
}

#[cfg(windows)]
fn platform_available() -> bool {
    !devices().is_empty()
}

/// The time to wait as a duration; what is not a sensible number (NaN, infinite) is nothing, an hour at most.
fn patience(seconds: f64) -> std::time::Duration {
    std::time::Duration::from_secs_f64(if seconds.is_finite() { seconds.clamp(0.0, 3600.0) } else { 0.0 })
}

#[cfg(unix)]
fn platform_available() -> bool {
    !platform_devices().is_empty()
}

#[cfg(not(any(unix, windows)))]
fn platform_available() -> bool {
    false
}

#[cfg(not(any(unix, windows)))]
fn platform_wait(_seconds: f64, _stop: &dyn Fn() -> bool, _want: Want) -> Option<Pressed> {
    None
}

/// The travel of an axis event of the joystick protocol of Linux on the scale `0..=65535`.
#[cfg(any(unix, test))]
fn linux_travel(raw: [u8; 8]) -> u32 {
    u32::from(i16::from_le_bytes([raw[4], raw[5]]).unsigned_abs()).saturating_mul(2).min(65_535)
}

#[cfg(unix)]
fn platform_wait(seconds: f64, stop: &dyn Fn() -> bool, want: Want) -> Option<Pressed> {
    use std::io::Read as _;
    use std::os::unix::fs::OpenOptionsExt as _;
    let mut open: Vec<(std::fs::File, SystemDevice)> = Vec::new();
    for device in platform_devices() {
        let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NONBLOCK).open(&device.path);
        if let Ok(file) = file {
            open.push((file, device));
        }
    }
    if open.is_empty() {
        return None;
    }
    let began = std::time::Instant::now();
    let end = began + patience(seconds);
    let mut picker = Picker::new(want);
    while std::time::Instant::now() < end {
        if stop() {
            return None;
        }
        let now_ms = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
        if let Some(pressed) = picker.settled(now_ms) {
            return Some(pressed);
        }
        for (file, device) in &mut open {
            let mut raw = [0u8; 8];
            // Not blocking: nothing to read is an error that just says "later". Everything that lies ready is
            // read in one go: right after opening a device with many buttons sends a long run of init events,
            // one per round would take seconds to get to the first real press.
            for _ in 0..1024 {
                if file.read_exact(&mut raw).is_err() {
                    break;
                }
                if let Some(input) = linux_event(raw) {
                    let travel = if is_axis_input(&input) { linux_travel(raw) } else { 0 };
                    let pressed = Pressed { id: device.id.clone(), input, name: device.name.clone() };
                    if let Some(pressed) = picker.feed(now_ms, pressed, travel) {
                        return Some(pressed);
                    }
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    None
}

/// How long the first reports of a stick are left out: a button that is held when the wait begins comes with the
/// first report of the device and is no press.
#[cfg(windows)]
const WARM_UP_MS: u64 = 700;

/// A press of a stick as what the page waits for: the id of the game of the device, the input (`button36`,
/// `rotz`) and the name of the device as the system lists it.
#[cfg(any(windows, test))]
fn pressed_from(press: &crate::stick_input::StickPress, known: &[SystemDevice]) -> Pressed {
    let id = ident_from_ids(u64::from(press.device.0), u64::from(press.device.1));
    let name = known.iter().find(|d| d.id == id).map(|d| d.name.clone()).unwrap_or_default();
    Pressed { id, input: press.input.clone(), name }
}

/// ⭐ The wait follows the sticks by Raw Input ([`crate::stick_input`]), as the joystick map does: every button of
/// the report (36 on an X56, not 32), the hats and the axes (pedals), and no joystick driver is asked.
#[cfg(windows)]
fn platform_wait(seconds: f64, stop: &dyn Fn() -> bool, want: Want) -> Option<Pressed> {
    use std::time::{Duration, Instant};
    let began = Instant::now();
    let end = began + patience(seconds);
    // One listener per process: a page that still holds it (it lets go by itself a few seconds after its last
    // look) is waited for.
    let listener = loop {
        if let Some(listener) = crate::stick_input::Listener::start() {
            break listener;
        }
        if stop() || Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let known = devices();
    let warm = Instant::now() + Duration::from_millis(WARM_UP_MS);
    let mut picker = Picker::new(want);
    while Instant::now() < end {
        if stop() {
            return None;
        }
        let presses = listener.take();
        let now_ms = u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX);
        if Instant::now() >= warm {
            for press in &presses {
                if let Some(pressed) = picker.feed(now_ms, pressed_from(press, &known), press.travel) {
                    return Some(pressed);
                }
            }
            if let Some(pressed) = picker.settled(now_ms) {
                return Some(pressed);
            }
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    None
}

#[cfg(unix)]
fn platform_devices() -> Vec<SystemDevice> {
    linux_devices_in(std::path::Path::new("/sys/class/input"), std::path::Path::new("/dev/input"))
}

#[cfg(not(any(unix, windows)))]
fn platform_devices() -> Vec<SystemDevice> {
    Vec::new()
}

#[cfg(windows)]
fn platform_devices() -> Vec<SystemDevice> {
    raw::devices()
}

#[cfg(windows)]
mod raw {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::sync::{Mutex, OnceLock};

    use windows_sys::Win32::Devices::HumanInterfaceDevice::HidD_GetProductString;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, OPEN_EXISTING};
    use windows_sys::Win32::UI::Input::{
        GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RID_DEVICE_INFO, RIDI_DEVICEINFO,
        RIDI_DEVICENAME, RIM_TYPEHID,
    };

    use super::{HidBlock, SystemDevice, counts_as_stick, ident_from_ids};

    /// The result of the functions when they fail.
    const FAIL: u32 = u32::MAX;

    /// The name of a device by its path: read once, then remembered (opening the device must not happen at
    /// every beat).
    fn names() -> &'static Mutex<HashMap<String, String>> {
        static NAMES: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
        NAMES.get_or_init(|| Mutex::new(HashMap::new()))
    }

    /// The raw list of the system: handle and type of every input device.
    fn list() -> Option<Vec<RAWINPUTDEVICELIST>> {
        let size = std::mem::size_of::<RAWINPUTDEVICELIST>() as u32;
        let mut count: u32 = 0;
        // SAFETY: a null buffer only asks how many devices there are; `count` is a valid number.
        if unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &raw mut count, size) } == FAIL {
            return None;
        }
        // A device can come in between counting and fetching: then the buffer is too small and the new count
        // is tried again.
        for _ in 0..3 {
            let slots = count.max(1);
            let mut buffer: Vec<RAWINPUTDEVICELIST> = vec![RAWINPUTDEVICELIST::default(); slots as usize];
            count = slots;
            // SAFETY: the buffer holds `count` entries and stays alive during the call.
            let got = unsafe { GetRawInputDeviceList(buffer.as_mut_ptr(), &raw mut count, size) };
            if got != FAIL {
                buffer.truncate(got as usize);
                return Some(buffer);
            }
        }
        None
    }

    /// The path of the device (`\\?\HID#VID_…`) or `None`.
    fn path_of(handle: HANDLE) -> Option<String> {
        let mut size: u32 = 0;
        // SAFETY: a null buffer only asks for the size (in characters).
        unsafe { GetRawInputDeviceInfoW(handle, RIDI_DEVICENAME, std::ptr::null_mut(), &raw mut size) };
        if size == 0 {
            return None;
        }
        let mut buffer: Vec<u16> = vec![0; size as usize + 1];
        // SAFETY: the buffer holds `size` characters plus one and stays alive during the call.
        let got = unsafe {
            GetRawInputDeviceInfoW(handle, RIDI_DEVICENAME, buffer.as_mut_ptr().cast::<c_void>(), &raw mut size)
        };
        if got == FAIL {
            return None;
        }
        let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        Some(String::from_utf16_lossy(&buffer[..end]))
    }

    /// The product name of a HID device or an empty text. ⚠ Opened **without** right to read or write (access
    /// 0): enough for the description, and it does not collide with the game that uses the stick.
    fn product_name(path: &str) -> String {
        let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide` ends in a zero and stays alive; the other arguments are plain numbers or null.
        let handle =
            unsafe { CreateFileW(wide.as_ptr(), 0, 1 | 2, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
        if handle.is_null() || handle == INVALID_HANDLE_VALUE {
            return String::new();
        }
        // 126 characters is the limit HID gives for strings; the buffer is given in bytes.
        let mut text = [0u16; 127];
        // SAFETY: the handle is valid until the next call; the buffer is as long as it is said to be.
        let ok = unsafe {
            HidD_GetProductString(handle, text.as_mut_ptr().cast::<c_void>(), std::mem::size_of_val(&text) as u32)
        };
        // SAFETY: the handle was opened above and is closed once.
        unsafe { CloseHandle(handle) };
        if ok == 0 {
            return String::new();
        }
        let end = text.iter().position(|c| *c == 0).unwrap_or(text.len());
        crate::text::py_strip(&String::from_utf16_lossy(&text[..end])).to_string()
    }

    /// `…&Col01` and `…&Col02` are two function blocks of one stick: the path without it is the key.
    fn key_of(path: &str) -> String {
        let lower = path.to_lowercase();
        let mut out = String::with_capacity(lower.len());
        let mut rest = lower.as_str();
        while let Some(at) = rest.find("&col") {
            out.push_str(&rest[..at]);
            let tail = &rest[at + 4..];
            let digits = tail.chars().take_while(char::is_ascii_hexdigit).count();
            if digits == 0 {
                out.push_str("&col");
            }
            rest = &tail[digits..];
        }
        out.push_str(rest);
        out
    }

    /// The name of the device at `path`: remembered, else read once.
    fn name_of(path: &str) -> String {
        if let Some(name) = names().lock().ok().and_then(|map| map.get(path).cloned()) {
            return name;
        }
        let name = product_name(path);
        // ⚠ An empty name is not kept (a device just plugged in may not be open yet): it is asked again at the
        // next look. 4.12 kept it until the end of the program.
        if !name.is_empty()
            && let Ok(mut map) = names().lock()
        {
            map.insert(path.to_string(), name.clone());
        }
        name
    }

    /// Every HID function block of the system: handle, usage page, usage, vendor and product.
    fn hid_list() -> Vec<(HANDLE, u16, u16, u16, u16)> {
        let Some(entries) = list() else { return Vec::new() };
        let mut out = Vec::new();
        for entry in entries {
            if entry.dwType != RIM_TYPEHID {
                continue;
            }
            if let Some((page, usage, vendor, product)) = hid_info(entry.hDevice) {
                out.push((entry.hDevice, page, usage, vendor, product));
            }
        }
        out
    }

    /// Usage page, usage, vendor and product of a HID device by its handle; `None` for another kind of device
    /// or where the system does not tell.
    pub(super) fn hid_info(handle: HANDLE) -> Option<(u16, u16, u16, u16)> {
        let mut info = RID_DEVICE_INFO { cbSize: std::mem::size_of::<RID_DEVICE_INFO>() as u32, ..Default::default() };
        let mut size = info.cbSize;
        // SAFETY: `info` is as large as `cbSize` says; `size` is a valid number.
        let got =
            unsafe { GetRawInputDeviceInfoW(handle, RIDI_DEVICEINFO, (&raw mut info).cast::<c_void>(), &raw mut size) };
        if got == FAIL || info.dwType != RIM_TYPEHID {
            return None;
        }
        // SAFETY: the type is `RIM_TYPEHID`, so the `hid` part of the union was filled.
        let hid = unsafe { info.Anonymous.hid };
        Some((hid.usUsagePage, hid.usUsage, (hid.dwVendorId & 0xFFFF) as u16, (hid.dwProductId & 0xFFFF) as u16))
    }

    pub(super) fn hid_blocks() -> Vec<HidBlock> {
        hid_list()
            .into_iter()
            .map(|(handle, page, usage, vendor, product)| HidBlock {
                name: path_of(handle).map(|path| name_of(&path)).unwrap_or_default(),
                vendor,
                product,
                page,
                usage,
            })
            .collect()
    }

    pub(super) fn devices() -> Vec<SystemDevice> {
        let mut seen: Vec<String> = Vec::new();
        let mut out = Vec::new();
        for (handle, page, usage, vendor, product) in hid_list() {
            if !counts_as_stick(page, usage) {
                continue;
            }
            let Some(path) = path_of(handle) else { continue };
            let key = key_of(&path);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            out.push(SystemDevice {
                id: ident_from_ids(u64::from(vendor), u64::from(product)),
                name: name_of(&path),
                path,
            });
        }
        out
    }

    #[cfg(test)]
    mod tests {
        use super::key_of;

        #[test]
        fn the_function_blocks_of_one_stick_have_one_key() {
            assert_eq!(
                key_of("\\\\?\\HID#VID_3344&PID_43F5&Col01#7&2"),
                key_of("\\\\?\\HID#VID_3344&PID_43F5&COL02#7&2")
            );
            assert_ne!(key_of("\\\\?\\HID#VID_3344&PID_43F5#7&2"), key_of("\\\\?\\HID#VID_3344&PID_43F6#7&2"));
            assert_eq!(key_of("a&colx"), "a&colx", "only digits after Col count as a block");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("versekit-inputdevice-{}-{name}", crate::testdir::run_tag()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("folder");
        dir
    }

    fn put(path: &std::path::Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
        std::fs::write(path, text).expect("file");
    }

    fn event(value: i16, kind: u8, number: u8) -> [u8; 8] {
        let v = value.to_le_bytes();
        [0, 0, 0, 0, v[0], v[1], kind, number]
    }

    #[test]
    fn a_press_of_a_stick_is_read_from_its_events_with_the_buttons_counted_from_one() {
        assert_eq!(
            linux_event(event(1, 0x01, 0)).as_deref(),
            Some("button1"),
            "Linux counts from zero, the game from one"
        );
        assert_eq!(linux_event(event(1, 0x01, 11)).as_deref(), Some("button12"));
        assert_eq!(linux_event(event(0, 0x01, 3)), None, "letting go is no press");
        assert_eq!(linux_event(event(1, 0x81, 3)), None, "the init bit only describes the state");
        assert_eq!(linux_event(event(24_000, 0x02, 1)).as_deref(), Some("y"));
        assert_eq!(linux_event(event(-24_000, 0x02, 3)).as_deref(), Some("rotx"));
        assert_eq!(linux_event(event(23_999, 0x02, 0)), None, "a shaky axis is no press");
        assert_eq!(linux_event(event(i16::MIN, 0x02, 0)).as_deref(), Some("x"), "the full left deflection");
        assert_eq!(linux_event(event(30_000, 0x02, 9)), None, "an axis the order does not know");
    }

    #[test]
    fn a_press_of_any_input_is_told_with_the_id_of_the_game_and_the_name_of_the_system() {
        use crate::stick_input::StickPress;
        let known =
            [SystemDevice { id: ident_from_ids(0x3344, 0x03F3), name: "Pedals".into(), ..SystemDevice::default() }];
        let press = |input: &str| StickPress { device: (0x3344, 0x03F3), handle: 7, input: input.into(), travel: 0 };
        // The 36th button of an X56 and an axis of the pedals: not within the 32 buttons of winmm.
        for input in ["button36", "rotz", "slider1", "hat1_up"] {
            let said = pressed_from(&press(input), &known);
            assert_eq!(said.input, input);
            assert_eq!(said.id, ident_from_ids(0x3344, 0x03F3));
            assert_eq!(said.name, "Pedals");
        }
        let other = StickPress { device: (0x0001, 0x0002), handle: 1, input: "x".into(), travel: 0 };
        assert_eq!(pressed_from(&other, &known).name, "", "no name is made up");
    }

    fn said(input: &str) -> Pressed {
        Pressed { id: "dev".into(), input: input.into(), name: String::new() }
    }

    /// Feeds `events` (at ms, input, travel) and asks every 50 ms until `until`; gives the input that counted.
    fn run(want: Want, events: &[(u64, &str, u32)], until: u64) -> Option<String> {
        let mut picker = Picker::new(want);
        for now in (0..=until).step_by(50) {
            for (_, input, travel) in events.iter().filter(|(at, _, _)| *at > now.saturating_sub(50) && *at <= now) {
                if let Some(pressed) = picker.feed(now, said(input), *travel) {
                    return Some(pressed.input);
                }
            }
            if let Some(pressed) = picker.settled(now) {
                return Some(pressed.input);
            }
        }
        None
    }

    #[test]
    fn a_button_line_takes_the_button_and_not_the_shake_of_the_stick() {
        // The stick moves a little and 40 % of an axis comes before the button: still the button.
        let events = [(100, "x", 26_000), (150, "button5", 0)];
        assert_eq!(run(Want::Button, &events, 1_000).as_deref(), Some("button5"));
        // Only an axis, and a big one: a button line waits on.
        assert_eq!(run(Want::Button, &[(100, "x", 65_000)], 2_000), None);
        // A hat direction is a button.
        assert_eq!(run(Want::Button, &[(100, "hat1_up", 0)], 500).as_deref(), Some("hat1_up"));
    }

    #[test]
    fn a_trigger_with_an_axis_first_still_gives_the_button_where_the_kind_is_not_known() {
        // A Virpil trigger: slider1 reports first, the button follows 120 ms later.
        let events = [(100, "slider1", 40_000), (220, "button3", 0)];
        assert_eq!(run(Want::Unknown, &events, 1_000).as_deref(), Some("button3"));
        // Without a button the axis counts after the settle time and with enough travel, not before.
        assert_eq!(run(Want::Unknown, &[(100, "x", 40_000)], 300), None);
        assert_eq!(run(Want::Unknown, &[(100, "x", 40_000)], 500).as_deref(), Some("x"));
        // A small shake of an axis is never taken.
        assert_eq!(run(Want::Unknown, &[(100, "x", 12_000)], 3_000), None);
    }

    #[test]
    fn an_axis_line_takes_the_axis_with_the_most_travel_and_no_button() {
        let events = [(100, "x", 36_000), (140, "button1", 0), (180, "y", 60_000), (220, "x", 40_000)];
        assert_eq!(run(Want::Axis, &events, 1_000).as_deref(), Some("y"), "not the first axis, and no button");
        assert_eq!(run(Want::Axis, &[(100, "button2", 0)], 2_000), None);
    }

    #[test]
    fn what_a_line_takes_comes_from_the_factory_setting_and_then_from_the_line_never_from_its_name() {
        assert_eq!(Want::of(Some("js1_x"), None), Want::Axis);
        assert_eq!(Want::of(Some("js1_rotz"), Some("button4")), Want::Axis, "the factory setting first");
        assert_eq!(Want::of(Some("js1_button5"), None), Want::Button);
        assert_eq!(Want::of(Some("js2_hat1_up"), None), Want::Button);
        assert_eq!(Want::of(None, Some("slider1")), Want::Axis);
        assert_eq!(Want::of(None, Some("js1_button3")), Want::Button);
        assert_eq!(Want::of(Some("xi_thumblx"), Some("")), Want::Unknown);
        assert_eq!(Want::of(None, None), Want::Unknown);
    }

    #[test]
    fn the_travel_of_a_linux_axis_event_is_scaled_to_the_full_range() {
        let event = |value: i16| {
            let b = value.to_le_bytes();
            [0, 0, 0, 0, b[0], b[1], 0x02, 0]
        };
        assert_eq!(
            (linux_travel(event(0)), linux_travel(event(16_000)), linux_travel(event(-32_768))),
            (0, 32_000, 65_535)
        );
    }

    /// By hand, with sticks plugged in: `cargo test -p versekit-core --lib -- input_device::tests::show --ignored
    /// --nocapture` lists what the system and the registry say, and waits ten seconds for a press.
    #[test]
    #[ignore = "needs sticks and a hand"]
    fn show_what_the_system_says_about_the_sticks() {
        println!("devices: {:#?}", devices());
        println!("available: {}", available());
        println!("press a button within ten seconds ...");
        println!("pressed: {:?}", wait(10.0, &|| false));
    }

    #[test]
    fn asking_whether_a_press_can_be_waited_for_does_not_fail() {
        let _ = available();
        assert_eq!(wait(0.0, &|| false), None, "no time, no press");
        assert_eq!(axis_name(0), Some("x"));
        assert_eq!(axis_name(8), None);
    }

    #[test]
    fn the_id_is_product_vendor_and_pidvid() {
        assert_eq!(ident_from_ids(0x3344, 0x43F5), "43F53344-0000-0000-0000-504944564944");
        assert_eq!(ident_from_ids(0x1, 0x2), "00020001-0000-0000-0000-504944564944");
    }

    #[test]
    fn the_joysticks_of_a_linux_system_come_with_their_id_in_the_order_of_their_names() {
        let root = scratch("linux");
        let (sys, dev) = (root.join("sys"), root.join("dev"));
        for (name, text, vendor, product) in
            [("js1", "Stick R\n", "3344\n", "43f5\n"), ("js0", " Stick L ", "0x3344", "43F4")]
        {
            put(&sys.join(name).join("device/name"), text);
            put(&sys.join(name).join("device/id/vendor"), vendor);
            put(&sys.join(name).join("device/id/product"), product);
            put(&dev.join(name), "");
        }
        put(&sys.join("js2/device/name"), "Without a device file");
        put(&sys.join("js3/device/name"), "Without numbers");
        put(&dev.join("js3"), "");
        put(&sys.join("event5/device/name"), "No joystick");
        put(&dev.join("event5"), "");
        let found = linux_devices_in(&sys, &dev);
        let line: Vec<(&str, &str)> = found.iter().map(|d| (d.name.as_str(), d.id.as_str())).collect();
        assert_eq!(
            line,
            [
                ("Stick L", "43F43344-0000-0000-0000-504944564944"),
                ("Stick R", "43F53344-0000-0000-0000-504944564944"),
                ("Without numbers", ""),
            ]
        );
        assert!(found[0].path.ends_with("js0"));
        assert!(linux_devices_in(&root.join("nothing"), &dev).is_empty());
    }

    /// The list of the system names a stick with the joystick handler and a game pad with an event file only; a keyboard
    /// and a mouse are no game device.
    #[test]
    fn the_list_of_the_system_names_the_sticks_and_pads_and_leaves_keyboards_and_mice() {
        let text = "I: Bus=0003 Vendor=3344 Product=43f5 Version=0111\n\
            N: Name=\"VPC Stick\"\nH: Handlers=event5 js0 \nB: PROP=0\nB: EV=10001b\n\
            B: KEY=ffff0000 0 0 0 100000000 0\nB: ABS=3f\n\n\
            I: Bus=0003 Vendor=054c Product=0ce6 Version=8111\n\
            N: Name=\"Wireless Controller\"\nH: Handlers=event7 \nB: EV=1b\n\
            B: KEY=7cdb000000000000 0 0 0 0\nB: ABS=3003f\n\n\
            I: Bus=0003 Vendor=046d Product=c339 Version=0111\n\
            N: Name=\"Keyboard\"\nH: Handlers=sysrq kbd event3 leds \nB: EV=120013\n\
            B: KEY=402000000 3802078f870f401 febfffdfffefffff fffffffffffffffe\nB: ABS=0\n\n\
            I: Bus=0003 Vendor=046d Product=c077 Version=0111\n\
            N: Name=\"Mouse\"\nH: Handlers=mouse0 event4 \nB: EV=17\nB: KEY=70000 0 0 0 0\nB: ABS=0\n";
        let found = linux_devices_from_proc(text);
        let line: Vec<(&str, &str, &str)> =
            found.iter().map(|d| (d.name.as_str(), d.path.as_str(), d.id.as_str())).collect();
        assert_eq!(
            line,
            [
                ("VPC Stick", "/dev/input/js0", "43F53344-0000-0000-0000-504944564944"),
                ("Wireless Controller", "/dev/input/event7", "0CE6054C-0000-0000-0000-504944564944"),
            ]
        );
        assert!(linux_devices_from_proc("").is_empty());
    }

    /// The `lParam` of a key that goes down: repeat count 1, the scan code, the extended flag.
    fn key_down(scan: isize, extended: bool) -> isize {
        1 | (scan << 16) | if extended { 1 << 24 } else { 0 }
    }

    #[test]
    fn the_number_block_is_told_by_its_scan_code_not_by_the_figure() {
        assert_eq!(number_block_key(key_down(0x4C, false)), Some("np_5"));
        assert_eq!(number_block_key(key_down(0x52, false)), Some("np_0"));
        assert_eq!(number_block_key(key_down(0x53, false)), Some("np_period"));
        assert_eq!(number_block_key(key_down(0x37, false)), Some("np_multiply"));
        assert_eq!(number_block_key(key_down(0x4E, false)), Some("np_add"));
        assert_eq!(number_block_key(key_down(0x4A, false)), Some("np_subtract"));
        assert_eq!(number_block_key(key_down(0x1C, true)), Some("np_enter"));
        assert_eq!(number_block_key(key_down(0x35, true)), Some("np_divide"));
        assert_eq!(number_block_key(key_down(0x47, true)), None, "the same code as an extended key is Home");
        assert_eq!(number_block_key(key_down(0x1C, false)), None, "Enter of the main block");
        assert_eq!(number_block_key(key_down(0x35, false)), None, "the slash of the main block");
        assert_eq!(number_block_key(key_down(0x0B, false)), None, "the 0 of the row of figures");
        assert_eq!(number_block_key(key_down(0x4C, false) | (1 << 30)), None, "the repeat of a key held down");
    }

    #[cfg(windows)]
    #[test]
    fn the_tap_notes_the_number_block_of_its_window_and_lets_go() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, HWND_MESSAGE, SendMessageW, WM_KEYDOWN,
        };
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a message-only window of this thread, never shown; the class name is a terminated wide string.
        let hwnd = unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                std::ptr::null(),
                0,
                0,
                0,
                0,
                0,
                HWND_MESSAGE,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        assert!(!hwnd.is_null(), "a window to listen on");
        // SAFETY: a key message to the window of this thread, handled at once.
        let send = |lparam: isize| unsafe { SendMessageW(hwnd, WM_KEYDOWN, 0, lparam) };
        let tap = tap::start_on(hwnd as isize).expect("the hook is set");
        send(key_down(0x4C, false));
        send(key_down(0x0B, false));
        send(key_down(0x1C, true));
        assert_eq!(tap.take(), ["np_5", "np_enter"], "only the number block, in order");
        assert!(tap.take().is_empty(), "taken once");
        drop(tap);
        send(key_down(0x4C, false));
        assert!(tap::take().is_empty(), "the hook went with the tap");
        // SAFETY: the window made above.
        unsafe { DestroyWindow(hwnd) };
    }

    #[test]
    fn asking_the_system_does_not_fail_and_every_stick_has_an_id_of_the_game() {
        for device in devices() {
            assert!(device.id.is_empty() || device.id.ends_with(ID_PATTERN_TAIL), "{device:?}");
        }
    }
}
