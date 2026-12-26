# nako-launcher

A minimal, ad-free Android TV home screen designed for a TV remote. Just your pinned apps, HDMI inputs, quick search, and rotating wallpapers, with none of the banner ads or recommended rows.

## Why nako-launcher

- **Made for a D-pad.** Launch apps, switch HDMI inputs, or jump to Settings with zero clutter.
- **Your apps, your order.** Browse or search all installed TV apps, pin favorites to Home, and reorder them right from the remote.
- **Fresh look on wake.** Rotates through your own set of wallpapers whenever the launcher starts fresh.
- **Fast and tiny.** Built in Rust with [Rune](https://github.com/anomalyco/rune) so it opens instantly on modest TV hardware.

## Build locally

Personal artwork and prebuilt APKs are not distributed; build with your own five 16:9 wallpapers (`vinyl.jpg`, `arcade.jpg`, `cat.jpg`, `fireflies.jpg`, `handheld.jpg`) and signing key:

```sh
ART_DIR=/path/to/wallpapers ./build.sh
```

Produces `target/nako-launcher-debug.apk` for Android TV (Android 11+, `armeabi-v7a`). Requires Rust (`armv7-linux-androideabi`), JDK 21, Kotlin 2.2, Android SDK (API 36), and Python with Pillow.
