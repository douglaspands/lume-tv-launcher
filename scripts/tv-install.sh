#!/usr/bin/env bash
#
# Installs a Lume APK on a TV (or the emulator) over adb and makes it the home screen.
#
# Usage:
#   scripts/tv-install.sh <serial> <apk> [--clean]
#
#   <serial>  the adb serial, e.g. 192.168.0.5:5555 or emulator-5554
#   <apk>     the APK to install, e.g. dist/lume-1.2.3-release-debugsigned.apk
#   --clean   uninstall first: the settings (files/config.v1) are lost and Lume starts from the
#             first use. Without it, Lume is installed over the one there and keeps them.
#
# Builds signed with the stable debug key of cache/ (scripts/container-build.sh) install over each
# other. A Lume signed with another key, or with a higher version code, does not: the script then
# stops and asks for --clean, instead of uninstalling on its own.

set -euo pipefail

usage() {
    sed -n '3,15p' "$0" | sed 's/^# \{0,1\}//'
    exit 2
}

[ $# -ge 2 ] || usage
serial="$1"
apk="$2"
shift 2
clean=false
for arg in "$@"; do
    case "${arg}" in
        --clean) clean=true ;;
        *) usage ;;
    esac
done

[ -f "${apk}" ] || { echo "error: ${apk} does not exist" >&2; exit 1; }
if ! adb -s "${serial}" get-state 2>/dev/null | grep -q device; then
    echo "error: ${serial} is not connected (adb connect ${serial})" >&2
    exit 1
fi

package="app.lume.tv"
if ${clean}; then
    if adb -s "${serial}" shell pm list packages "${package}" | tr -d '\r' | grep -qx "package:${package}"; then
        echo "Uninstalling ${package} from ${serial} (--clean: the settings go with it)..."
        adb -s "${serial}" uninstall "${package}" >/dev/null
    fi
fi

echo "Installing $(basename "${apk}") on ${serial}..."
# The whole output is checked: a failed install still ends with a line that looks harmless.
output="$(adb -s "${serial}" install -r "${apk}" 2>&1 || true)"
if ! grep -q '^Success' <<<"${output}"; then
    echo "${output}" >&2
    if grep -qE 'INSTALL_FAILED_UPDATE_INCOMPATIBLE|signatures do not match|INSTALL_FAILED_VERSION_DOWNGRADE' <<<"${output}"; then
        echo "error: the Lume on ${serial} has another signature or a newer version code," >&2
        echo "       so it cannot be installed over. Run again with --clean (the settings are lost)." >&2
    else
        echo "error: the install failed" >&2
    fi
    exit 1
fi

adb -s "${serial}" shell cmd package set-home-activity "${package}/.LumeActivity" >/dev/null
if ${clean}; then
    echo "Installed from the first use; Lume is the home screen."
else
    echo "Installed over the previous one (settings kept); Lume is the home screen."
fi
