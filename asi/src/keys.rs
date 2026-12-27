//! Keyboard skip: `[` = previous song, `]` = next song, read while the game window is in front. The presses go into
//! the same queue as the controller's (pad.rs) and link.rs acts on them only while the game plays our station.
//! `keyboard_skip = false` in vi_radio.toml turns it off. GetAsyncKeyState reads the physical key state, so a key
//! bound in the game (or the keyboard layout) does not matter.
use crate::{log, pad};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::thread::JoinHandle;
use std::time::Duration;
use windows_sys::Win32::Foundation::WAIT_OBJECT_0;
use windows_sys::Win32::System::Threading::WaitForSingleObject;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_OEM_4, VK_OEM_6};

const POLL: Duration = Duration::from_millis(16);
static STOP: AtomicBool = AtomicBool::new(false);
static THREAD: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

fn down(vk: u16) -> bool { unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 } }

pub fn start() {
    let mut t = match THREAD.lock() { Ok(t) => t, Err(_) => return };
    if t.is_some() || crate::QUIT.load(Ordering::SeqCst) { return; }
    STOP.store(false, Ordering::SeqCst);
    match std::thread::Builder::new().name("vi_radio keys".into()).spawn(run) {
        Ok(h) => { *t = Some(h); log("keys: [ = previous song, ] = next song (while the game window is in front)"); }
        Err(e) => log(&format!("keys: thread spawn failed: {e}")),
    }
}

/// Stop the thread and wait for it (up to 5 s). true = gone.
pub fn stop() -> bool {
    STOP.store(true, Ordering::SeqCst);
    let h = match THREAD.lock() { Ok(mut t) => t.take(), Err(_) => return false };
    let Some(h) = h else { return true };
    use std::os::windows::io::AsRawHandle;
    if unsafe { WaitForSingleObject(h.as_raw_handle() as _, 5000) } != WAIT_OBJECT_0 {
        log("keys: thread did not stop within 5 s");
        if let Ok(mut t) = THREAD.lock() { *t = Some(h); }
        return false;
    }
    let _ = h.join();
    true
}

fn run() {
    // one baseline reading: a key already held when the game starts is not a press
    let mut last = [down(VK_OEM_4), down(VK_OEM_6)];
    while !STOP.load(Ordering::SeqCst) {
        let front = pad::game_in_front();
        for (i, (vk, skip, what)) in [(VK_OEM_4, pad::Skip::Previous, "previous"), (VK_OEM_6, pad::Skip::Next, "next")]
            .into_iter().enumerate()
        {
            let now = down(vk);
            if now && !last[i] && front {
                pad::push(skip);
                log(&format!("keys: {what} song ([ or ])"));
            }
            last[i] = now;
        }
        std::thread::sleep(POLL);
    }
}