# nako-launcher
A minimal, remote-first Android TV home screen built with Rust and Rune.

The app can be selected as the default Home screen or opened from Apps.
Use the D-pad and OK to open apps, HDMI inputs or Settings. HDMI needs a
matching numbered input label and a TV app that handles passthrough links.

Open Apps to browse or search the TV apps Android exposes. Press OK to
launch, or hold OK for App info, pin or unpin. Installed banners appear on Home with
app names as a fallback. For non-system apps, Uninstall opens Android’s
confirmation screen. Back closes the menu without changing anything.

Hold OK on a pinned app to pick it up. Left and Right swap it with a
neighbor. Press OK to save or Back to cancel. Press Down for App info,
Unpin or, when available, Uninstall. App info opens the selected app’s
Android settings, where you can choose Force stop when available.

Opening the app cold or returning after it stopped picks another wallpaper.
The clock, focus and Apps dialog leave it alone. The last wallpaper
name and ordered list of pinned packages are saved locally.

## Local debug build

For native iteration on x86-64 Linux, use `nako-cargo build --locked` with [nako-cargo](https://github.com/QuillDev/nako/blob/develop/clients/README.md#run-locally) on `PATH` for Cranelift and Kache. The ARMv7 APK build keeps LLVM and uses Kache when installed.

Linux x86-64, Rust with `rustup target add armv7-linux-androideabi`, JDK 21,
Kotlin 2.2, jq, zip, Python with Pillow 10.1+, and the Android SDK (platform
36, build-tools 36.0.0, NDK 29.0.14206865). Set `ANDROID_HOME` to the SDK.
If using a newer Kotlin compiler, set `KOTLIN_STDLIB` to a Kotlin 2.2 stdlib
jar for D8.

Provide five local 16:9 images named `vinyl.jpg`, `arcade.jpg`, `cat.jpg`,
`fireflies.jpg` and `handheld.jpg` outside the checkout. The build embeds
scaled and shaded copies, not the originals.

```sh
ART_DIR=/path/to/wallpapers ./build.sh
```

This produces `target/nako-launcher-debug.apk` for Android 11 (API 30),
`armeabi-v7a` only. It does not install anything. Keep `target/debug.keystore`
for subsequent local updates.
