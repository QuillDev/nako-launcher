#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
# Shares wallpapers, icons and the signing key with the default build one folder up.
main=$PWD/..
target=$main/target
sdk=${ANDROID_HOME:?Set ANDROID_HOME to your SDK}
ndk=${ANDROID_NDK_HOME:-$sdk/ndk/29.0.14206865}
tools=$sdk/build-tools/36.0.0
jar=$sdk/platforms/android-36/android.jar
mkdir -p "$target"
work=$(mktemp -d "$target/build.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{assets,res/drawable-xhdpi,apk/lib/armeabi-v7a}
cp -r "$main"/android/res/. android/res/. "$work/res/"
cp android/assets/* "$work/assets/"
python3 "$main/android/art.py" "${ART_DIR:?Set ART_DIR to your wallpaper directory}" "$work"

ANDROID_NDK_HOME=$ndk bash native/android-view/armv7/build.sh launcher "$work/apk/lib/armeabi-v7a"

"$tools/aapt2" compile --dir "$work/res" -o "$work/res.zip"
"$tools/aapt2" link -I "$jar" --manifest android/AndroidManifest.xml \
    --rename-manifest-package bot.nako.launcher.blood --java "$work/java" -A "$work/assets" -o "$work/base.apk" "$work/res.zip"
javac --release 11 -cp "$jar" -d "$work/res-classes" "$work/java/bot/nako/launcher/R.java" \
    native/platform/android/view/src/moe/quill/nativeui/*.java
jar cf "$work/res.jar" -C "$work/res-classes" .

compiler=$(readlink -f "$(command -v kotlinc)")
stdlib=${KOTLIN_STDLIB:-${compiler%/*}/../lib/kotlin-stdlib.jar}
kotlinc -language-version 2.2 -no-stdlib -cp "$jar:$stdlib:$work/res.jar" -jvm-target 11 -d "$work/classes.jar" \
    android/*.kt "$main/android/Scenes.kt"
"$tools/d8" --lib "$jar" --min-api 30 --output "$work/apk" \
    "$work/classes.jar" "$work/res.jar" "$stdlib"
(cd "$work/apk" && zip -qr "$work/base.apk" classes*.dex lib)
"$tools/zipalign" -f 4 "$work/base.apk" "$work/aligned.apk"

key=$target/debug.keystore
if [[ ! -f $key ]]; then
    keytool -genkeypair -keystore "$key" -storepass android -keypass android \
        -alias androiddebugkey -dname 'CN=Android Debug' -keyalg RSA -validity 10000
fi
apk=$target/nako-launcher-blood-debug.apk
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --out "$apk" "$work/aligned.apk"
"$tools/apksigner" verify --verbose "$apk"
echo "$apk"
