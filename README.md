# JJ's Fun Library of Things (LoT)

## Project overview

The `lib.rs` package is a reusable library for game mechanics and other general-purpose
utilities, such as testing tools or non-game functionality. The `main.rs` application provides
a simple cross-platform interface for desktop and mobile where users can play the games from lib.rs without ads
or distractions.

The GUI is implemented with Dioxus and kept separate from the library in [`src/gui/`](src/gui).
The shell, pages, components, and application state are modular so a native renderer such as
Dioxus Blitz can replace the current desktop renderer with minimal application-level changes.

## Design goals

The game modules prioritize compact memory representations first, with speed kept as a close
second priority. Chess uses packed piece codes and Tic-Tac-Toe uses a single 32-bit state.

## Android release build

Install the Dioxus CLI, Android SDK/NDK, Rust Android target, and Java. Both scripts build an
ARM64 release APK. Omit the keystore path to create an unsigned APK, or supply a JKS path to sign
and verify it. Signing prompts for an optional key alias, then `apksigner` securely prompts for
passwords.

```powershell
.\build.ps1
.\build.ps1 C:\path\to\release-key.jks
```

```bash
bash ./build.sh
bash ./build.sh /path/to/release-key.jks
```

Without a keystore, the unsigned APK is written to
`target/dx/jj-lib/release/android/app/app/build/outputs/apk/release/app-release-unsigned.apk`.
With a keystore, the signed APK is written to
`target/dx/jj-lib/release/android/app/app/build/outputs/apk/release/app-release.apk`.
Keep your keystore and its passwords private; do not commit them.