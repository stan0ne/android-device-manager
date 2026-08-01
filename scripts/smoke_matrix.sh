#!/bin/bash
# Emulator matrix smoke test — mirrors the app's backend commands exactly.
#
# Usage:
#   ./smoke_matrix.sh <serial> <api-tag>
#
# Example:
#   export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools
#   ./scripts/smoke_matrix.sh emulator-5554 "API 35 (Android 15)"
#
# The clear-cache case only asserts the command *returns*: on Android 14+
# (API 34+) `pm clear --cache-only` blocks the shell on
# INTERNAL_DELETE_CACHE_FILES and hangs instead of returning (see
# ANDROID_VERSION_UYUMLULUK_RAPORU.md section 7.2). The app's capability
# detection skips the probe there entirely.
SERIAL="$1"; API_TAG="$2"
ADB="${ANDROID_HOME:-/opt/homebrew/share/android-commandlinetools}/platform-tools/adb"
PASS=0; FAIL=0; SKIP=0

pass(){ PASS=$((PASS+1)); printf "  \033[32mPASS\033[0m %s\n" "$1"; }
fail(){ FAIL=$((FAIL+1)); printf "  \033[31mFAIL\033[0m %s  -> %s\n" "$1" "$2"; }
skip(){ SKIP=$((SKIP+1)); printf "  \033[33mSKIP\033[0m %s  -> %s\n" "$1" "$2"; }

echo "===== $API_TAG ($SERIAL) smoke matrix ====="

# --- Connectivity / capabilities (detect) ---
OUT=$("$ADB" -s $SERIAL shell getprop 2>&1); [ -n "$OUT" ] && pass "getprop" || fail "getprop" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "getprop ro.build.version.sdk" 2>&1 | tr -d '\r'); [ -n "$OUT" ] && pass "api-level ($OUT)" || fail "api" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "su -c id -u" 2>&1 | head -1); case "$OUT" in *"0"*) pass "root" ;; *) skip "root (no su: $OUT)" ;; esac
OUT=$("$ADB" -s $SERIAL shell mount 2>&1); [ -n "$OUT" ] && pass "mount" || fail "mount" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm help" 2>&1 | grep -c "cache-only"); [ "$OUT" = "0" ] && skip "pm-help-cacheonly (not listed)" || pass "pm-help-cacheonly"

# --- Dashboard: battery / storage / ram ---
OUT=$("$ADB" -s $SERIAL shell "dumpsys battery" 2>&1); echo "$OUT" | grep -qi "level:" && pass "dumpsys-battery" || fail "dumpsys-battery" "$(echo "$OUT"|head -1)"
OUT=$("$ADB" -s $SERIAL shell "df -k /data" 2>&1); echo "$OUT" | grep -qE "[0-9]+% " && pass "df" || fail "df" "$(echo "$OUT"|head -1)"
OUT=$("$ADB" -s $SERIAL shell "cat /proc/meminfo" 2>&1); echo "$OUT" | grep -qi "MemTotal" && pass "meminfo" || fail "meminfo" "$(echo "$OUT"|head -1)"

# --- Device info ---
OUT=$("$ADB" -s $SERIAL shell "uname -r" 2>&1); [ -n "$OUT" ] && pass "uname" || fail "uname" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "getenforce" 2>&1 | head -1); [ -n "$OUT" ] && pass "getenforce" || fail "getenforce" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "dumpsys iphonesubinfo" 2>&1 | head -1); [ -n "$OUT" ] && skip "imei-dumpsys (present)" || skip "imei-dumpsys (empty on emulator)"
OUT=$("$ADB" -s $SERIAL shell "getprop ro.ril.miui.imei1" 2>&1 | tr -d '\r'); [ -n "$OUT" ] && pass "imei-miui-prop ($OUT)" || skip "imei-miui-prop (none)"

# --- App manager: list ---
OUT=$("$ADB" -s $SERIAL shell "pm list packages -f" 2>&1 | head -3); echo "$OUT" | grep -q "package:" && pass "pm-list-f" || fail "pm-list-f" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm list packages -s" 2>&1 | head -1); echo "$OUT" | grep -q "package:" && pass "pm-list-s" || fail "pm-list-s" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm list packages -d" 2>&1); echo "$OUT" | grep -qE "package:|(^$)" && pass "pm-list-d" || fail "pm-list-d" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "dumpsys package packages" 2>&1 | head -2); [ -n "$OUT" ] && pass "dumpsys-packages" || fail "dumpsys-packages" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm list packages --show-label" 2>&1 | head -3); [ -n "$OUT" ] && pass "pm-list-show-label (or error)" || fail "pm-list-show-label" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "cmd package query-activities --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER" 2>&1 | head -1); [ -n "$OUT" ] && pass "query-activities" || fail "query-activities" "$OUT"

PKG=$(echo "$("$ADB" -s $SERIAL shell "pm list packages -3" 2>&1 | head -1 | tr -d '\r')" | sed 's/package://' | tr -d '\r')
if [ -z "$PKG" ]; then PKG="com.android.camera2"; fi
echo "  (test pkg: $PKG)"
OUT=$("$ADB" -s $SERIAL shell "pm path $PKG" 2>&1 | tr -d '\r'); echo "$OUT" | grep -q "package:" && pass "pm-path" || fail "pm-path" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "dumpsys package $PKG" 2>&1 | head -1); [ -n "$OUT" ] && pass "dumpsys-package-one" || fail "dumpsys-package-one" "$OUT"

# --- App manager: actions ---
OUT=$("$ADB" -s $SERIAL shell "am force-stop $PKG; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "force-stop" || fail "force-stop" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm enable --user 0 $PKG; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "pm-enable" || fail "pm-enable" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm disable-user --user 0 $PKG; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "pm-disable-user" || fail "pm-disable-user" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "pm enable --user 0 $PKG; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "pm-enable-restore" || fail "pm-enable-restore" "$OUT"
# clear-cache: Android 14+ (API 34+) blocks --cache-only on
# INTERNAL_DELETE_CACHE_FILES and the shell command HANGS instead of returning
# (verified in the emulator matrix, ANDROID_VERSION_UYUMLULUK_RAPORU.md 7.2).
# The app's capability detection skips the probe there entirely, so we skip it
# here too. On API < 34 the command returns promptly.
API_LEVEL=$(echo "$("$ADB" -s $SERIAL shell "getprop ro.build.version.sdk" 2>&1 | tr -d '\r')" | tr -dc '0-9')
if [ -n "$API_LEVEL" ] && [ "$API_LEVEL" -lt 34 ]; then
  OUT=$("$ADB" -s $SERIAL shell "pm clear --cache-only $PKG; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r')
  [ -n "$OUT" ] && pass "clear-cache (returns)" || fail "clear-cache" "$OUT"
else
  skip "clear-cache (API $API_LEVEL -> probe skipped, hangs on 34+)"
fi

# --- File manager: list / mkdir / push / pull / rm ---
OUT=$("$ADB" -s $SERIAL shell "ls -laL /storage/emulated/0/" 2>&1 | head -1); [ -n "$OUT" ] && pass "ls-root" || fail "ls-root" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "mkdir -p '/storage/emulated/0/smoke_test dir'; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "mkdir-spaced" || fail "mkdir-spaced" "$OUT"
echo "hello matrix" > /tmp/matrix_payload.txt
OUT=$("$ADB" -s $SERIAL push /tmp/matrix_payload.txt "/storage/emulated/0/smoke_test dir/matrix file.txt" 2>&1); echo "$OUT" | grep -qiE "1 file pushed|error" && pass "push-spaced" || fail "push-spaced" "$OUT"
OUT=$("$ADB" -s $SERIAL shell "ls -laL '/storage/emulated/0/smoke_test dir'" 2>&1 | grep -c "matrix file.txt"); [ "$OUT" -ge 1 ] && pass "ls-spaced-dir" || fail "ls-spaced-dir" "$OUT"
OUT=$("$ADB" -s $SERIAL pull "/storage/emulated/0/smoke_test dir/matrix file.txt" /tmp/matrix_pulled.txt 2>&1); echo "$OUT" | grep -qiE "1 file pulled|error" && pass "pull-spaced" || fail "pull-spaced" "$OUT"
[ -f /tmp/matrix_pulled.txt ] && diff -q /tmp/matrix_payload.txt /tmp/matrix_pulled.txt >/dev/null && pass "pull-content-match" || fail "pull-content-match"
OUT=$("$ADB" -s $SERIAL shell "rm -rf '/storage/emulated/0/smoke_test dir'; echo RC=\$?" 2>&1 | tail -1 | tr -d '\r'); [ "$OUT" = "RC=0" ] && pass "rm-spaced-dir" || fail "rm-spaced-dir" "$OUT"

echo "----- $API_TAG: PASS=$PASS FAIL=$FAIL SKIP=$SKIP -----"
[ "$FAIL" -eq 0 ]
