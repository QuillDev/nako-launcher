#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
sdk=${ANDROID_HOME:?Set ANDROID_HOME to your SDK}
ndk=${ANDROID_NDK_HOME:-$sdk/ndk/29.0.14206865}
bin=$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin
tools=$sdk/build-tools/36.0.0
jar=$sdk/platforms/android-36/android.jar
target=armv7-linux-androideabi
export CC_armv7_linux_androideabi=$bin/armv7a-linux-androideabi30-clang
export CXX_armv7_linux_androideabi=$CC_armv7_linux_androideabi++
export AR_armv7_linux_androideabi=$bin/llvm-ar
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER=$CC_armv7_linux_androideabi
export CARGO_TARGET_DIR=$PWD/target
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/build"
mkdir -p target
work=$(mktemp -d "$PWD/target/build.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work"/{assets,res/drawable-xhdpi,apk/lib/armeabi-v7a}
cp -r android/res/. "$work/res/"
python3 android/art.py "${ART_DIR:?Set ART_DIR to your wallpaper directory}" "$work"

if [[ -z ${CI:-} && -z ${RUSTC_WRAPPER+x} ]] && command -v kache >/dev/null; then
    export RUSTC_WRAPPER=kache
fi
cargo build --locked --target "$target"
rune=$(cargo metadata --format-version 1 --locked --filter-platform "$target" |
    jq -r '.packages[] | select(.name == "rune") | .manifest_path')
so=target/$target/debug/libnako_launcher.so
python3 "${rune%/*}/../../scripts/check_android_so.py" --so "$so" \
    --clang "$CC_armv7_linux_androideabi" --nm "$bin/llvm-nm" --readelf "$bin/llvm-readelf" \
    --require-symbol JNI_OnLoad --require-symbol Java_bot_nako_launcher_HomeActivity_setImage \
    --require-symbol Java_bot_nako_launcher_HomeActivity_setClock \
    --require-symbol Java_bot_nako_launcher_HomeActivity_setPins
"$bin/llvm-strip" --strip-unneeded -o "$work/apk/lib/armeabi-v7a/libnako_launcher.so" "$so"

"$tools/aapt2" compile --dir "$work/res" -o "$work/res.zip"
"$tools/aapt2" link -I "$jar" --manifest android/AndroidManifest.xml \
    --java "$work/java" -A "$work/assets" -o "$work/base.apk" "$work/res.zip"
javac --release 11 -d "$work/res-classes" "$work/java/bot/nako/launcher/R.java"
jar cf "$work/res.jar" -C "$work/res-classes" .

compiler=$(readlink -f "$(command -v kotlinc)")
stdlib=${KOTLIN_STDLIB:-${compiler%/*}/../lib/kotlin-stdlib.jar}
kotlinc -language-version 2.2 -no-stdlib -cp "$jar:$stdlib:$work/res.jar" -jvm-target 11 -d "$work/classes.jar" \
    "${rune%/*}"/android/src/main/java/dev/rune/*.kt android/*.kt
"$tools/d8" --lib "$jar" --min-api 30 --output "$work/apk" \
    "$work/classes.jar" "$work/res.jar" "$stdlib"
(cd "$work/apk" && zip -qr "$work/base.apk" classes*.dex lib)
"$tools/zipalign" -f 4 "$work/base.apk" "$work/aligned.apk"

key=target/debug.keystore
if [[ ! -f $key ]]; then
    keytool -genkeypair -keystore "$key" -storepass android -keypass android \
        -alias androiddebugkey -dname 'CN=Android Debug' -keyalg RSA -validity 10000
fi
apk=target/nako-launcher-debug.apk
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --out "$apk" "$work/aligned.apk"
"$tools/apksigner" verify --verbose "$apk"
echo "$apk"
