//! The parts of Windows the app needs beyond its window: one running copy, start at sign-in, and physical key positions.
use futures::channel::mpsc::UnboundedSender;
use std::{
    cell::{Cell, RefCell},
    sync::{Mutex, PoisonError, mpsc},
};
use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, LPARAM, LRESULT, WPARAM},
        System::Threading::{CreateEventW, GetCurrentProcess, GetCurrentThreadId, INFINITE, SetEvent, SetProcessWorkingSetSize, WaitForSingleObject},
        UI::{
            Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, MOD_NOREPEAT, RegisterHotKey, SendInput, VK_F24, VK_KANJI},
            WindowsAndMessaging::{
                ASFW_ANY, AllowSetForegroundWindow, CallNextHookEx, GetMessageW, HC_ACTION, MSG, PostThreadMessageW, SetWindowsHookExW, WH_KEYBOARD, WM_HOTKEY, WM_QUIT,
            },
        },
    },
    core::w,
};

/// Calls `on_second` whenever another copy starts. Returns false in that other copy, which should leave.
pub fn only_copy(on_second: impl Fn() + Send + 'static) -> bool {
    unsafe {
        let Ok(event) = CreateEventW(None, false, false, w!("Local\\local.zoom75.manager")) else { return true };
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // The first copy may then come to the front in this one's place.
            let _ = AllowSetForegroundWindow(ASFW_ANY);
            let _ = SetEvent(event);
            return false;
        }
        let event = event.0 as usize;
        std::thread::spawn(move || {
            let event = windows::Win32::Foundation::HANDLE(event as _);
            while WaitForSingleObject(event, INFINITE).0 == 0 {
                on_second();
            }
        });
        true
    }
}

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const NAME: &str = "ZOOM75 Manager";
/// Passed by Windows at sign-in: start in the tray without a window.
pub const HIDDEN: &str = "--hidden";

/// Gives Windows back the memory that only the window used. What the app still needs comes back on its own.
pub fn trim_memory() {
    if let Err(e) = unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) } {
        eprintln!("memory: {e}");
    }
}

pub fn autostart() -> bool {
    windows_registry::CURRENT_USER.open(RUN).and_then(|k| k.get_string(NAME)).is_ok()
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    let change = || -> Result<(), Box<dyn std::error::Error>> {
        let key = windows_registry::CURRENT_USER.create(RUN)?;
        if on {
            key.set_string(NAME, format!("\"{}\" {HIDDEN}", std::env::current_exe()?.display()))?;
        } else {
            key.remove_value(NAME)?;
        }
        Ok(())
    };
    change().map_err(|e| format!("自動起動を変えられません。（{e}）"))
}

/// The thread that waits for F24, while there is one.
static IME_KEY: Mutex<Option<u32>> = Mutex::new(None);

/// While on, F24 works as 半角/全角 in every program: it switches the Japanese input method.
pub fn ime_key(on: bool) {
    let mut waiting = IME_KEY.lock().unwrap_or_else(PoisonError::into_inner);
    if on == waiting.is_some() {
        return;
    }
    if let Some(thread) = waiting.take() {
        let _ = unsafe { PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        return;
    }
    let (ready, started) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        if let Err(e) = RegisterHotKey(None, 1, MOD_NOREPEAT, VK_F24.0.into()) {
            eprintln!("F24: {e}");
            return;
        }
        let _ = ready.send(GetCurrentThreadId());
        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            if message.message == WM_HOTKEY {
                let key = |flags| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VK_KANJI, dwFlags: flags, ..Default::default() } } };
                SendInput(&[key(Default::default()), key(KEYEVENTF_KEYUP)], size_of::<INPUT>() as i32);
            }
        }
    });
    *waiting = started.recv().ok();
}

/// A key on the keyboard by its position, as a USB HID usage, whatever layout or input method Windows uses.
#[derive(Debug, Clone, Copy)]
pub struct Physical {
    pub code: u8,
    pub down: bool,
    pub repeat: bool,
}

thread_local! {
    static KEYS: RefCell<Option<UnboundedSender<Physical>>> = const { RefCell::new(None) };
    static TAKE: Cell<bool> = const { Cell::new(false) };
}

/// Reports every key this thread's windows get. Call it on the thread that owns the windows.
pub fn watch_keys(to: UnboundedSender<Physical>) {
    KEYS.set(Some(to));
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD, Some(on_key), None, GetCurrentThreadId()) };
    if let Err(e) = hook {
        eprintln!("keyboard hook: {e}");
    }
}

/// While on, keys are only reported and do nothing else in the app.
pub fn take_keys(on: bool) {
    TAKE.set(on);
}

extern "system" fn on_key(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let bits = l.0 as u32;
        if let Some(code) = usage((bits >> 16) as u8, bits & 1 << 24 != 0) {
            let key = Physical { code, down: bits >> 31 == 0, repeat: bits >> 30 == 1 };
            KEYS.with_borrow(|k| k.as_ref().map(|k| k.unbounded_send(key)));
            // Releases pass, so nothing in the app believes a key is still held.
            if TAKE.get() && key.down {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

/// From a PC scan code (set 1) to a USB HID usage.
fn usage(scan: u8, extended: bool) -> Option<u8> {
    Some(match (extended, scan) {
        (true, 0x1C) => 0x58,
        (true, 0x1D) => 0xE4,
        (true, 0x35) => 0x54,
        (true, 0x36) => 0xE5,
        (true, 0x37) => 0x46,
        (true, 0x38) => 0xE6,
        (true, 0x45) => 0x53,
        (true, 0x46) => 0x48,
        (true, 0x47) => 0x4A,
        (true, 0x48) => 0x52,
        (true, 0x49) => 0x4B,
        (true, 0x4B) => 0x50,
        (true, 0x4D) => 0x4F,
        (true, 0x4F) => 0x4D,
        (true, 0x50) => 0x51,
        (true, 0x51) => 0x4E,
        (true, 0x52) => 0x49,
        (true, 0x53) => 0x4C,
        (true, 0x5B) => 0xE3,
        (true, 0x5C) => 0xE7,
        (true, 0x5D) => 0x65,
        (true, _) => return None,
        (false, 0x01) => 0x29,
        (false, 0x02..=0x0B) => 0x1E + (scan - 0x02),
        (false, 0x10..=0x19) => letter(b"QWERTYUIOP"[scan as usize - 0x10]),
        (false, 0x1E..=0x26) => letter(b"ASDFGHJKL"[scan as usize - 0x1E]),
        (false, 0x2C..=0x32) => letter(b"ZXCVBNM"[scan as usize - 0x2C]),
        (false, 0x0C) => 0x2D,
        (false, 0x0D) => 0x2E,
        (false, 0x0E) => 0x2A,
        (false, 0x0F) => 0x2B,
        (false, 0x1A) => 0x2F,
        (false, 0x1B) => 0x30,
        (false, 0x1C) => 0x28,
        (false, 0x1D) => 0xE0,
        (false, 0x27) => 0x33,
        (false, 0x28) => 0x34,
        (false, 0x29) => 0x35,
        (false, 0x2A) => 0xE1,
        (false, 0x2B) => 0x31,
        (false, 0x33) => 0x36,
        (false, 0x34) => 0x37,
        (false, 0x35) => 0x38,
        (false, 0x36) => 0xE5,
        (false, 0x37) => 0x55,
        (false, 0x38) => 0xE2,
        (false, 0x39) => 0x2C,
        (false, 0x3A) => 0x39,
        (false, 0x3B..=0x44) => 0x3A + (scan - 0x3B),
        (false, 0x45) => 0x48,
        (false, 0x46) => 0x47,
        (false, 0x47..=0x49) => 0x5F + (scan - 0x47),
        (false, 0x4A) => 0x56,
        (false, 0x4B..=0x4D) => 0x5C + (scan - 0x4B),
        (false, 0x4E) => 0x57,
        (false, 0x4F..=0x51) => 0x59 + (scan - 0x4F),
        (false, 0x52) => 0x62,
        (false, 0x53) => 0x63,
        (false, 0x57 | 0x58) => 0x44 + (scan - 0x57),
        (false, 0x64..=0x6E) => 0x68 + (scan - 0x64),
        (false, 0x76) => 0x73,
        (false, 0x70) => 0x88,
        (false, 0x71 | 0xF1) => 0x91,
        (false, 0x72 | 0xF2) => 0x90,
        (false, 0x73) => 0x87,
        (false, 0x79) => 0x8A,
        (false, 0x7B) => 0x8B,
        (false, 0x7D) => 0x89,
        _ => return None,
    })
}

fn letter(l: u8) -> u8 {
    4 + (l - b'A')
}

#[cfg(test)]
mod tests {
    use super::usage;

    #[test]
    fn scan_codes_become_the_usages_the_keyboard_uses() {
        assert_eq!(usage(0x1E, false), Some(0x04)); // A
        assert_eq!(usage(0x0B, false), Some(0x27)); // 0
        assert_eq!(usage(0x32, false), Some(0x10)); // M
        assert_eq!(usage(0x48, true), Some(0x52)); // up arrow
        assert_eq!(usage(0x48, false), Some(0x60)); // numpad 8
        assert_eq!(usage(0x45, true), Some(0x53)); // Num Lock, which Windows flags as extended
    }
}
