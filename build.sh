#!/usr/bin/env bash
set -euo pipefail

if [[ $# -gt 1 ]]; then
    echo "Usage: ./build.sh [path-to-keystore.jks]" >&2
    exit 2
fi

keystore=
if [[ $# -eq 1 ]]; then
    if [[ -z "$1" ]]; then
        echo "Keystore path cannot be empty." >&2
        exit 2
    fi
    keystore=$1
    if [[ "$keystore" != /* ]]; then
        keystore="$PWD/$keystore"
    fi
    if [[ ! -f "$keystore" ]]; then
        echo "Keystore file not found: $keystore" >&2
        exit 2
    fi
fi

if [[ -n "${JAVA_HOME:-}" && ! -x "$JAVA_HOME/bin/java" ]]; then
    java_path=$(command -v java || true)
    if [[ -n "$java_path" ]]; then
        java_home=$(java -XshowSettings:properties -version 2>&1 |
            sed -n 's/^[[:space:]]*java.home = //p' | head -n 1)
        if [[ -n "$java_home" ]]; then
            export JAVA_HOME=$java_home
            echo "Using Java from PATH: $JAVA_HOME"
        else
            echo "JAVA_HOME is invalid and the Java home could not be determined." >&2
            exit 1
        fi
    else
        echo "JAVA_HOME is invalid and java is not available on PATH." >&2
        exit 1
    fi
fi

if [[ -n "${ANDROID_SDK_ROOT:-}" ]]; then
    sdk=$ANDROID_SDK_ROOT
elif [[ -n "${ANDROID_HOME:-}" ]]; then
    sdk=$ANDROID_HOME
elif [[ "$(uname -s)" == "Darwin" ]]; then
    sdk="$HOME/Library/Android/sdk"
else
    sdk="$HOME/Android/Sdk"
fi
if [[ ! -d "$sdk" ]]; then
    echo "Android SDK not found. Set ANDROID_SDK_ROOT or ANDROID_HOME." >&2
    exit 1
fi

if [[ -n "$keystore" ]]; then
    apksigner=
    for candidate in "$sdk"/build-tools/*/apksigner; do
        if [[ -x "$candidate" ]]; then
            apksigner=$candidate
        fi
    done
    if [[ -z "$apksigner" ]]; then
        echo "apksigner not found under $sdk/build-tools. Install Android SDK Build-Tools." >&2
        exit 1
    fi
fi

root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cd "$root"

dx build --platform android --target aarch64-linux-android --release

android_project="$root/target/dx/jj-lib/release/android/app"
if [[ ! -f "$android_project/gradlew" ]]; then
    echo "Generated Gradle wrapper not found: $android_project/gradlew" >&2
    exit 1
fi
(
    cd "$android_project"
    ./gradlew assembleRelease
)

output_dir="$android_project/app/build/outputs/apk/release"
unsigned_apk="$output_dir/app-release-unsigned.apk"
signed_apk="$output_dir/app-release.apk"
if [[ ! -f "$unsigned_apk" ]]; then
    echo "Gradle did not produce the expected APK: $unsigned_apk" >&2
    exit 1
fi

if [[ -n "$keystore" ]]; then
    read -r -p "Key alias (leave blank if the keystore contains only one key): " key_alias
    sign_args=(sign --ks "$keystore")
    if [[ -n "$key_alias" ]]; then
        sign_args+=(--ks-key-alias "$key_alias")
    fi
    "$apksigner" "${sign_args[@]}" --out "$signed_apk" "$unsigned_apk"
    "$apksigner" verify --verbose "$signed_apk"

    echo "Signed release APK: $signed_apk"
else
    echo "WARNING: No keystore supplied; this release APK is unsigned and cannot be installed or distributed as-is." >&2
    echo "Unsigned release APK: $unsigned_apk"
fi
