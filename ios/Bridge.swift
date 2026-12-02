// Native iOS side of the bridge. Every `@_cdecl` function here is a plain C symbol
// that Rust declares in src/native.rs; the linker joins them when Xcode builds the app.
//
// Rust may call these from any thread. Anything that touches UIKit must hop to the
// main thread, as below.

import UIKit

@_cdecl("native_haptic")
public func native_haptic(_ kind: Int32) {
    DispatchQueue.main.async {
        switch kind {
        case 0: UIImpactFeedbackGenerator(style: .light).impactOccurred()
        case 1: UIImpactFeedbackGenerator(style: .medium).impactOccurred()
        case 2: UIImpactFeedbackGenerator(style: .heavy).impactOccurred()
        case 3: UINotificationFeedbackGenerator().notificationOccurred(.success)
        default: UINotificationFeedbackGenerator().notificationOccurred(.error)
        }
    }
}

@_cdecl("native_keep_screen_awake")
public func native_keep_screen_awake(_ awake: Bool) {
    DispatchQueue.main.async {
        UIApplication.shared.isIdleTimerDisabled = awake
    }
}
