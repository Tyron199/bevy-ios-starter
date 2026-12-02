//! Calls from Rust into native iOS code (`ios/Bridge.swift`).
//!
//! Pattern for adding a native feature:
//! 1. In Bridge.swift, write a function marked `@_cdecl("native_something")`.
//! 2. Declare it in the `unsafe extern "C"` block below (iOS only).
//! 3. Wrap it in a safe Rust function with a desktop fallback, so the game still
//!    runs and can be tested on desktop.
//!
//! For data going the other way (Swift -> Rust), export a
//! `#[unsafe(no_mangle)] pub extern "C" fn` from Rust, declare it in
//! `ios/Bridging-Header.h`, and call it from Swift. Swift may call it from any
//! thread, so store what it sends in a Mutex and read it from a Bevy system.

#[cfg(target_os = "ios")]
unsafe extern "C" {
    fn native_haptic(kind: i32);
    fn native_keep_screen_awake(awake: bool);
}

#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub enum Haptic {
    Light = 0,
    Medium = 1,
    Heavy = 2,
    Success = 3,
    Error = 4,
}

/// Plays a haptic on iOS. Logs on desktop.
pub fn haptic(kind: Haptic) {
    #[cfg(target_os = "ios")]
    unsafe {
        native_haptic(kind as i32);
    }
    #[cfg(not(target_os = "ios"))]
    bevy::log::info!("haptic: {kind:?}");
}

/// Stops iOS from dimming and locking the screen. Games usually want this on.
pub fn keep_screen_awake(awake: bool) {
    #[cfg(target_os = "ios")]
    unsafe {
        native_keep_screen_awake(awake);
    }
    #[cfg(not(target_os = "ios"))]
    let _ = awake;
}
