# Bevy iOS Starter

A bare-bones template for iPhone games written in Rust with [Bevy](https://bevy.org),
built in the cloud by Codemagic and delivered to your phone through TestFlight.
No Mac needed.

The placeholder game is a dot that follows your finger; each tap bumps a counter and
plays a haptic. Replace `src/game.rs` with your game.

## Layout

```
src/
  lib.rs       app entry point and window setup (desktop vs iOS)
  game.rs      the game (replace me)
  native.rs    Rust -> iOS calls (haptics, keep screen awake), with desktop fallbacks
  dev.rs       desktop-only helpers (headless screenshots)
scripts/
  configure.sh   set the app's name and bundle ID
  codemagic.py   start and watch Codemagic builds (needs CODEMAGIC_TOKEN)
  stub-cc.sh     stand-in C compiler for cross-checking iOS Rust code on Linux
ios/
  main.swift          app entry: calls game_main() in Rust
  Bridge.swift        native iOS functions Rust can call
  Bridging-Header.h   Rust functions Swift can call
  Assets.xcassets     app icon (replace icon-1024.png, 1024x1024, no transparency)
app.env          app name + bundle ID (set with scripts/configure.sh)
project.yml      XcodeGen spec; the Xcode project is generated in CI, never committed
codemagic.yaml   cloud builds: unsigned compile check, and signed TestFlight upload
```

## Run on desktop

```sh
cargo run --release                          # phone-shaped window; mouse = finger
GAME_WINDOW=844x390 cargo run --release      # landscape
GAME_SCREENSHOT=shot.png cargo run --release # save a screenshot after 2 s and quit
```

## Start a new app from this template

The easy way: click **Use this template** on GitHub, create the repo, and give Claude
the link. `CLAUDE.md` has the full runbook, so Claude can do every step below for you;
you just accept the TestFlight invite at the end.

By hand:

1. On GitHub, click **Use this template** and create the new repo.
2. Set its identity: `scripts/configure.sh "My Game" com.tyron199.mygame`, then commit.
3. Apple setup for the new bundle ID (done once per app, in the browser):
   - register the bundle ID in Certificates, Identifiers & Profiles
   - create the app record in App Store Connect
   - create an **App Store** provisioning profile for it with the existing distribution certificate
4. Codemagic setup:
   - add the repo as an application
   - in Code signing identities → iOS provisioning profiles → **Fetch profiles**, add the new profile
5. Run the **ios-testflight** workflow. In App Store Connect → TestFlight, create an
   internal group with automatic distribution and add yourself. Accept the invite once;
   after that, every build lands on your phone.

Already shared by all apps, no per-app work: the App Store Connect API key in Codemagic
(Developer Portal integration), the Apple Distribution certificate, and the GitHub connection.

## Known constraint: Xcode 26

Apps built with the iOS 27 SDK (Xcode 27) must adopt Apple's UIScene lifecycle or they
fail to launch. winit 0.30, Bevy's windowing layer, doesn't yet, so the workflows pin
Xcode 26, whose builds run fine on iOS 27. Move to Xcode 27 once Bevy/winit supports
UIScene, and before Apple stops accepting Xcode 26 uploads.
