#!/usr/bin/env bash
# Tests the launcher's update decision: older, same, newer, test builds.
set -u
LEONUESEN_SOURCE_ONLY=1 . "$(dirname "$0")/AppRun.sh"
fail=0
check() { # installed latest expected(yes/no)
	if version_newer "$1" "$2"; then got=yes; else got=no; fi
	if [[ "$got" == "$3" ]]; then echo "ok   $1 -> $2: update=$got"; else echo "FAIL $1 -> $2: update=$got, want $3"; fail=1; fi
}
check v0.1.0 v0.1.0 no
check v0.1.0 v0.1.1 yes
check v0.1.1 v0.1.0 no
check v0.1.0 v0.2.0 yes
check v0.9.0 v0.10.0 yes
check v1.0.0 v0.99.99 no
check v0.1.0-test.1 v0.1.0-test.2 yes
check v0.1.0-test.2 v0.1.0-test.1 no
check v0.1.0-test.7 v0.1.0 yes
check v0.1.0 v0.1.0-test.7 no
check v0.1.0 v0.1.1-test.1 yes
check v0.1.0-3-gabc1234 v0.1.0 yes
check v0.1.0-3-gabc1234 v0.1.0-test.1 yes
check v0.2.0-3-gabc1234 v0.1.9 no
check garbage v0.0.1 yes
[[ "$(version_label v0.3.3-test.7)" == "v0.3.3 test 7" ]] && echo "ok   label" || { echo "FAIL label"; fail=1; }
# The view-tree wineserver: a hard-link copy of a (fake) Proton folder with
# the bundled wineserver in it, used only when the check passes.
T="$(mktemp -d)"
log() { printf '%s\n' "$*" >>"$T/log"; }
HERE="$T/app"; DATA_ROOT="$T/data"; LOG_DIR="$T/logs"
mkdir -p "$HERE/lib/wineserver" "$LOG_DIR" "$T/Proton - Experimental/files/bin"
echo bundled >"$HERE/lib/wineserver/wineserver"; chmod 755 "$HERE/lib/wineserver/wineserver"
echo "1 experimental-11.0-test" >"$T/Proton - Experimental/version"
echo stock >"$T/Proton - Experimental/files/bin/wineserver"; chmod 755 "$T/Proton - Experimental/files/bin/wineserver"
fake_proton() { # behaviour of the check: ok | mismatch | broken
	printf '#!/bin/sh\ncase "%s" in ok) exit 0 ;; mismatch) echo "wine client error:0: version mismatch 931/930." >&2; exit 1 ;; *) exit 3 ;; esac\n' "$1" \
		>"$T/Proton - Experimental/proton"
	chmod 755 "$T/Proton - Experimental/proton"
}
vt() { # case expected-RUN_PROTON-suffix expected-stamp-line-2
	PROTON="$T/Proton - Experimental/proton"; RUN_PROTON="$PROTON"
	view_tree_server
	local got_run="${RUN_PROTON#"$T"/}" got_stamp
	got_stamp="$(sed -n 2p "$DATA_ROOT/proton-viewtree/Proton_-_Experimental.stamp" 2>/dev/null)"
	if [[ "$got_run" == "$2" && "$got_stamp" == "$3" ]]; then echo "ok   wineserver $1"; else echo "FAIL wineserver $1: run=$got_run stamp=$got_stamp"; fail=1; fi
}
fake_proton ok
vt ok "data/proton-viewtree/Proton_-_Experimental/proton" ok
[[ "$(cat "$DATA_ROOT/proton-viewtree/Proton_-_Experimental/files/bin/wineserver")" == bundled && \
   "$(cat "$T/Proton - Experimental/files/bin/wineserver")" == stock ]] \
	&& echo "ok   wineserver copy keeps Proton's own untouched" || { echo "FAIL wineserver copy"; fail=1; }
vt "ok again (no new check)" "data/proton-viewtree/Proton_-_Experimental/proton" ok
echo "2 experimental-11.0-next" >"$T/Proton - Experimental/version.new" && mv "$T/Proton - Experimental/version.new" "$T/Proton - Experimental/version"
fake_proton mismatch
vt "mismatch after a Proton update" "Proton - Experimental/proton" mismatch
echo "3 experimental-11.0-later" >"$T/Proton - Experimental/version.new" && mv "$T/Proton - Experimental/version.new" "$T/Proton - Experimental/version"
fake_proton broken
vt "check failed (tried again next start)" "Proton - Experimental/proton" ""
LEONUESEN_STOCK_WINESERVER=1 vt "turned off" "Proton - Experimental/proton" ""
rm -rf "$T"
exit $fail
