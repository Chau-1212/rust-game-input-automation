use std::{
    thread,
    time::{Duration, Instant},
};
use windows::Win32::UI::Input::KeyboardAndMouse::*;

fn main() {
    println!("Click macro running (hold E to click, press F5 to exit)");
    click();
}

fn listen_click(key: i32) -> bool {
    unsafe { GetAsyncKeyState(key) < 0 }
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

    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: mouse_left },
    }
}

fn click() {
    // General setting
    let cps: u64 = 240;
    let batch = [mouse_left(1), mouse_left(2)];
    const DEBUG: bool = false;

    // Timed loop component
    let mut next = Instant::now();
    let mut count = 0;
    let mut report = Instant::now();
    let interval = Duration::from_micros(1_000_000 / cps);

    while !listen_click(0x74) {
        // F5 to exit
        if listen_click(0x45) {
            // E
            let now = Instant::now();
            if now >= next {
                unsafe {
                    SendInput(&batch, std::mem::size_of::<INPUT>() as i32);
                }
                count += 1;
                next += interval; // no drift
                if next < now {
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
