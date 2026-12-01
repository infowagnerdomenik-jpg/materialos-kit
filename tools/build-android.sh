#!/bin/sh
# Builds the catalog app as an Android APK (arm64, Android 14+) → target/<app id>.apk, signed with the debug
# key (for testing only).
#
#   tools/build-android.sh
#
# Needs: Qt 6 for Android under ~/Qt (QT_ROOT), Android SDK/NDK under ~/Android/Sdk, JDK 17 (JAVA_HOME),
# Rust with the target aarch64-linux-android.
set -e
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
QT="${QT_ROOT:-$HOME/Qt/6.12.1}"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$(ls -d "$ANDROID_SDK_ROOT"/ndk/* | sort -V | tail -1)}"
export JAVA_HOME="${JAVA_HOME:-$HOME/.local/share/m3e-qt-tools/jdk17}"
export PATH="$HOME/.cargo/bin:$JAVA_HOME/bin:$PATH"

# debug key (like Android Studio: ~/.android/debug.keystore, password "android")
KEYSTORE="$HOME/.android/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
    mkdir -p "$HOME/.android"
    keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -alias androiddebugkey -keypass android \
        -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US"
fi
export QT_ANDROID_KEYSTORE_PATH="$KEYSTORE" QT_ANDROID_KEYSTORE_ALIAS=androiddebugkey \
       QT_ANDROID_KEYSTORE_STORE_PASS=android QT_ANDROID_KEYSTORE_KEY_PASS=android

# build directory without spaces (androiddeployqt does not accept spaces in QML import paths)
BUILD="${M3E_ANDROID_BUILD_DIR:-$HOME/.cache/materialos-kit/android}"
"$QT/android_arm64_v8a/bin/qt-cmake" -S "$ROOT" -B "$BUILD" -G Ninja \
    -DCMAKE_BUILD_TYPE=Release \
    -DQT_HOST_PATH="$QT/gcc_64" \
    -DANDROID_SDK_ROOT="$ANDROID_SDK_ROOT" \
    -DANDROID_NDK_ROOT="$ANDROID_NDK_ROOT" \
    -DQT_ANDROID_SIGN_APK=ON \
    -DQT_ANDROID_BUILD_ALL_ABIS=OFF
# remove libraries of earlier packages (androiddeployqt only adds)
rm -rf "$BUILD/app/android-build/libs" "$BUILD/app/android-build/build"
cmake --build "$BUILD" --target apk

APK=$(find "$BUILD/app" -name "*release-signed.apk" | head -1)
[ -n "$APK" ] || APK=$(find "$BUILD/app" -name "*.apk" | head -1)
ID=$(sed -n 's/^set(M3E_CONFIG_APP_ID "\(.*\)")/\1/p' "$BUILD/app/catalog_config/config.cmake")
mkdir -p "$ROOT/target"
cp "$APK" "$ROOT/target/$ID.apk"
ls -la "$ROOT/target/$ID.apk"
