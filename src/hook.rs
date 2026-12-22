use crate::{MASTER_ENABLED, listen_click, mouse_left, shift};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
static ENABLED: AtomicBool = AtomicBool::new(false);
static CLICKED: AtomicBool = AtomicBool::new(false);
static SWALLOWED: AtomicBool = AtomicBool::new(false);
pub static SHIFT_LOCK_STATE: AtomicBool = AtomicBool::new(false);
static LSHIFT_DOWN: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn keyboard_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(l.0 as *const KBDLLHOOKSTRUCT) };
        if (info.flags.0 & LLKHF_INJECTED.0) == 0 && info.vkCode == VK_LSHIFT.0 as u32 {
            let msg = w.0 as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                if !LSHIFT_DOWN.swap(true, SeqCst) && MASTER_ENABLED.load(SeqCst) {
                    let on = !SHIFT_LOCK_STATE.fetch_xor(true, SeqCst);
                    println!("Shift lock: {}", on);
                }
            } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                LSHIFT_DOWN.store(false, SeqCst);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

unsafe extern "system" fn mouse_hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code >= 0 {
        let info = unsafe { &*(l.0 as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0 {
            // a real click, not one from a program
            let msg = w.0 as u32;
            if msg == WM_LBUTTONDOWN && MASTER_ENABLED.load(SeqCst) && ENABLED.load(SeqCst) {
                SWALLOWED.store(true, SeqCst);
                CLICKED.store(true, SeqCst);
                return LRESULT(1); // block it
            }
            if msg == WM_LBUTTONUP && SWALLOWED.swap(false, SeqCst) {
                return LRESULT(1); // block its release too
            }
        }
    }
    unsafe { CallNextHookEx(None, code, w, l) }
}

fn macro_loop() {
    let size = std::mem::size_of::<INPUT>() as i32;
    let send = |input: INPUT| {
        unsafe { SendInput(&[input], size) };
        thread::sleep(Duration::from_millis(20));
    };
    let mut v_was_down = false;

    loop {
        if !MASTER_ENABLED.load(SeqCst) {
            ENABLED.store(false, SeqCst);
            CLICKED.store(false, SeqCst);
            v_was_down = listen_click(0x56);
            thread::sleep(Duration::from_millis(10));
            continue;
        }

        let v_down = listen_click(0x56);
        if v_down && !v_was_down {
            let on = !ENABLED.fetch_xor(true, SeqCst);
            println!(
                "{}",
                if on {
                    "Shift Click - ON"
                } else {
                    "Shift Click - OFF"
                }
            );
        }
        v_was_down = v_down;

        if CLICKED.swap(false, SeqCst) {
            println!("macro click");
            send(shift(1));
            send(shift(2));
            send(mouse_left(1));
            send(mouse_left(2));
            send(shift(1));
            send(shift(2));
            thread::sleep(Duration::from_millis(80)); // extra bounce/cooldown buffer
            CLICKED.store(false, SeqCst); // drop any bounce/clicks that happened mid-sequence
        }
        thread::sleep(Duration::from_millis(1));
    }
}

pub fn run() {
    thread::spawn(macro_loop);
    unsafe {
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), None, 0).expect("mouse hook failed");
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook), None, 0)
            .expect("keyboard hook failed");
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {} // keeps the hook running
    }
}
