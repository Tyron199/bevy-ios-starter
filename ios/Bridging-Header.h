// Rust functions visible to Swift. Add a declaration here for every
// `#[unsafe(no_mangle)] pub extern "C" fn` you export from Rust for Swift to call.
#pragma once

#include <stdbool.h>
#include <stdint.h>

/// Starts the game. Never returns: winit takes over the main thread.
void game_main(void);
