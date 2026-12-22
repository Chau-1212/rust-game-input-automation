use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::{thread, time::Duration};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
mod hook;

pub static MASTER_ENABLED: AtomicBool = AtomicBool::new(false);

fn main() {
    println!(
        r#"
        ╔══════════════════════════════╗
        ║           MACRO              ║
        ╠══════════════════════════════╣
        ║  F5  : Master Toggle         ║
        ║  C   : Back Curve            ║
        ║  V   : Shift + Click Toggle  ║
        ╠══════════════════════════════╣
        ║                              ║
        ╚══════════════════════════════╝
        "#
    );
    thread::spawn(master_loop);
    thread::spawn(curving_loop);
    thread::spawn(click);
    hook::run();
}

fn master_loop() {
    let mut f5_was_down = false;

    loop {
        let f5_down = listen_click(0x74); // F5
        if f5_down && !f5_was_down {
            let on = !MASTER_ENABLED.fetch_xor(true, SeqCst);
            println!("Master: {}", if on { "ON" } else { "OFF" });
        }
        f5_was_down = f5_down;

        if MASTER_ENABLED.load(SeqCst) {
            // Everything is available to use while Master is ON
        }

        thread::sleep(Duration::from_millis(1));
    }
}

fn listen_click(key: i32) -> bool {
    let is_pressed = unsafe {
        GetAsyncKeyState(key) < 0 // Make it return false
    };
    is_pressed
}

#[allow(dead_code)]
fn f(flag: i8) -> INPUT {
    let flags: KEYBD_EVENT_FLAGS = if flag == 1 {
        KEYBD_EVENT_FLAGS(0)
    } else {
        KEYEVENTF_KEYUP
    };
    let f = KEYBDINPUT {
        wVk: VIRTUAL_KEY(0x46),
        wScan: 0x21,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    };

    let fdown = INPUT_0 { ki: f };

    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: fdown,
    }
}

fn mouse_left(flag: i8) -> INPUT {
    let flags: MOUSE_EVENT_FLAGS = if flag == 1 {
        MOUSEEVENTF_LEFTDOWN
    } else {
        MOUSEEVENTF_LEFTUP
    };
    let mouse_left = MOUSEINPUT {
        dx: 0,
        dy: 0,
        mouseData: 0,
        dwFlags: flags,
        time: 0,
        dwExtraInfo: 0,
    };

    let mouse_left = INPUT_0 { mi: mouse_left };

    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: mouse_left,
    }
}

#[allow(dead_code)]
fn generate_batch(count: usize) -> Vec<INPUT> {
    let mut event = Vec::with_capacity(count * 2);

    for _ in 0..count {
        event.push(mouse_left(1));
        event.push(mouse_left(2))
    }
    event
}

fn click() {
    //General setting
    let cps: u64 = 240;
    let batch = [mouse_left(1), mouse_left(2)];
    const DEBUG: bool = false;

    //Import
    use std::time::Instant;

    //Timed loop component.
    let mut next = Instant::now(); //start stop watch
    let mut count = 0;
    let mut report = Instant::now();
    let interval = Duration::from_micros(1_000_000 / cps);

    loop {
        if !MASTER_ENABLED.load(SeqCst) {
            thread::sleep(Duration::from_millis(10));
            next = Instant::now();
            continue;
        }

        if listen_click(0x45) {
            // E
            let now = Instant::now();
            if now >= next {
                // First time. Now == Next
                unsafe {
                    SendInput(&batch, std::mem::size_of::<INPUT>() as i32);
                }
                count += 1;
                next += interval; // no drift
                if next < now {
                    //Now will get bigger as time run
                    next = now + interval; // no burst after a pause
                }
            }
            std::hint::spin_loop();
        } else {
            thread::sleep(Duration::from_millis(1)); // rest while idle
        }
        if DEBUG {
            debug(&mut count, &mut report);
        }

        fn debug(count: &mut u32, report: &mut Instant) {
            if report.elapsed() >= Duration::from_secs(1) {
                println!("{} CPS sent", count);
                *count = 0;
                *report = Instant::now();
            }
        }
    }
}

fn mouse_move(dx: i32, dy: i32) -> INPUT {
    let mouse_move = MOUSEINPUT {
        dx: dx,
        dy: dy,
        mouseData: 0,
        dwFlags: MOUSEEVENTF_MOVE,
        dwExtraInfo: 0,
        time: 0,
    };

    let mouse_move = INPUT_0 { mi: mouse_move };

    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: mouse_move,
    }
}

fn shift(flag: i8) -> INPUT {
    let flags: KEYBD_EVENT_FLAGS = if flag == 1 {
        KEYBD_EVENT_FLAGS(0)
    } else {
        KEYEVENTF_KEYUP
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: 0x2A, // left Shift
                dwFlags: KEYEVENTF_SCANCODE | flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn curving_loop() {
    loop {
        if !MASTER_ENABLED.load(SeqCst) {
            thread::sleep(Duration::from_millis(10));
            continue;
        }

        if listen_click(0x43) {
            if hook::SHIFT_LOCK_STATE.load(SeqCst) {
                back_curve();
            } else {
                shiftlock_back_curve();
            }
        }

        thread::sleep(Duration::from_millis(1));
    }
}
// Mouse move 275 for 180 spin
fn shiftlock_back_curve() {
    let shift = [shift(1), shift(2)];
    let look_355 = [mouse_move(355, 0)];
    let look_neg_355 = [mouse_move(-355, 0)];
    let click = [mouse_left(1), mouse_left(2)];
    let size = std::mem::size_of::<INPUT>() as i32;

    unsafe {
        SendInput(&shift, size); // Enter shift lock
        thread::sleep(Duration::from_millis(15));
        SendInput(&look_355, size); //look back
        thread::sleep(Duration::from_millis(10));
        SendInput(&click, size); // click
        thread::sleep(Duration::from_millis(10));
        SendInput(&look_neg_355, size); // look forward
        thread::sleep(Duration::from_millis(10));
        SendInput(&shift, size); //Exit shiftlock
    }
    thread::sleep(Duration::from_millis(100));
}

fn back_curve() {
    //use when user isi already in shift lock
    let look_355 = [mouse_move(355, 0)];
    let look_neg_355 = [mouse_move(-355, 0)];
    let click = [mouse_left(1), mouse_left(2)];
    let size = std::mem::size_of::<INPUT>() as i32;

    unsafe {
        SendInput(&look_355, size); //look back
        thread::sleep(Duration::from_millis(5));
        SendInput(&click, size); // click
        thread::sleep(Duration::from_millis(10));
        SendInput(&look_neg_355, size); // look forward
        thread::sleep(Duration::from_millis(10))
    }
    thread::sleep(Duration::from_millis(100));
}
