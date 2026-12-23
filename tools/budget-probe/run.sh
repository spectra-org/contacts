#!/usr/bin/env bash
# How fast the window shows the cached list: a local CardDAV server
# (tools/fake-carddav) with PROBE_CARDS more made-up cards, photos on every
# other one, the service synced (thumbnails made) first, then the window
# started on a private Xvfb and timed from the command: qml (loaded), hello,
# view (the window built), listed (the list in), drawn (the first frame
# with rows), photo (the first thumbnail shown). Fails above BUDGET_MS to
# the first frame with rows.
#   tools/sandbox tools/budget-probe/run.sh [<spectra-contacts>]   (inside tools/sandbox)
# Env: BUDGET_MS (1000), PROBE_CARDS (500), QS (else PATH). Photos need
# ImageMagick's `magick` on PATH (else none).
# Never the user's server, keyring or session: radicale on 127.0.0.1, a
# password file, temp state, a private Xvfb, DBUS_SESSION_BUS_ADDRESS=disabled:.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
bin=${1:-$(command -v spectra-contacts || true)}
qs=${QS:-$(command -v qs || true)}
cards=${PROBE_CARDS:-500}
budget_ms=${BUDGET_MS:-1000}
[ -x "$bin" ] && [ -x "$qs" ] || {
    echo "budget-probe: needs spectra-contacts (argument or PATH) and qs" >&2
    exit 2
}
rt=$(mktemp -d "${TMPDIR:-/tmp}/contacts-probe.XXXXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    for p in "${pids[@]}"; do wait "$p" 2>/dev/null || true; done
    case $rt in */contacts-probe.??????) rm -rf -- "$rt" ;; esac
}
trap cleanup EXIT INT TERM
export HOME=$rt XDG_RUNTIME_DIR=$rt/run XDG_STATE_HOME=$rt/state XDG_CONFIG_HOME=$rt/config XDG_CACHE_HOME=$rt/cache
export DBUS_SESSION_BUS_ADDRESS=disabled: SPECTRA_SERVICES=spawn SPECTRA_CONTACTS=$bin
unset WAYLAND_DISPLAY HYPRLAND_INSTANCE_SIGNATURE DISPLAY SPECTRA_SOCKET
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_STATE_HOME" "$XDG_CONFIG_HOME"
chmod 700 "$XDG_RUNTIME_DIR"

port=5299
"$repo/tools/fake-carddav" "$rt/dav" "$port" >"$rt/dav.log" 2>&1 &
pids+=($!)
for _ in $(seq 100); do
    [ -e "$rt/dav/ready" ] && break
    sleep 0.1
done
[ -e "$rt/dav/ready" ] || {
    cat "$rt/dav.log" >&2
    exit 1
}

# Made-up people; a few photos (800 px JPEGs, as phones keep them) shared round.
first=(Ana Ben Clara Daniel Elif Felix Greta Hannah Ines Jonas Kenji Lena Maya Noah Oskar Priya)
last=(Weiss Okafor Ortiz Becker Demir Fischer Lindqvist Cole Rivera Sato Vogel Natarajan Novak Berg)
photos=()
if command -v magick >/dev/null; then
    for i in 0 1 2 3 4 5 6 7; do
        magick -size 800x800 "plasma:" -seed "$i" -quality 85 "$rt/p$i.jpg" 2>/dev/null &&
            photos+=("$(base64 -w0 "$rt/p$i.jpg")")
    done
fi
u=http://127.0.0.1:$port/me/contacts
for i in $(seq "$cards"); do
    f=${first[i % ${#first[@]}]} l=${last[(i / ${#first[@]}) % ${#last[@]}]}
    body="BEGIN:VCARD"$'\r\n'"VERSION:3.0"$'\r\n'"UID:p$i"$'\r\n'"FN:$f $l $i"$'\r\n'"N:$l $i;$f;;;"$'\r\n'
    body+="EMAIL:${f,,}.${l,,}.$i@example.org"$'\r\n'"TEL:+49 30 555 $i"$'\r\n'
    if [ ${#photos[@]} -gt 0 ] && [ $((i % 2)) = 0 ]; then
        body+="PHOTO;ENCODING=b;TYPE=JPEG:${photos[i % ${#photos[@]}]}"$'\r\n'
    fi
    body+="END:VCARD"$'\r\n'
    printf '%s' "$body" | curl -s -f -o /dev/null -u me:fake-pw -X PUT -H 'Content-Type: text/vcard' --data-binary @- "$u/p$i.vcf"
done

cat >"$rt/contacts.toml" <<T
enable = true
[[accounts]]
name = "local"
url = "http://127.0.0.1:$port/"
username = "me"
password_file = "$rt/dav/pw"
T
export SPECTRA_CONTACTS_CONFIG=$rt/contacts.toml
"$bin" serve >"$rt/serve.log" 2>&1 &
svc=$!
pids+=($svc)
s=$(date +%s%N)
# The service reads its config after it answers: sync once it is on.
for i in $(seq 100); do
    "$bin" sync >"$rt/sync.out" 2>&1 && break
    [ "$i" = 100 ] && {
        cat "$rt/sync.out" "$rt/serve.log" >&2
        exit 1
    }
    sleep 0.1
done
echo "budget-probe: synced $cards more cards (${#photos[@]} photos shared round) in $((($(date +%s%N) - s) / 1000000)) ms"

. "$repo/tools/lib/xvfb.sh"
xvfb_up 1920x1200x24 "$rt/xvfb.log" || {
    cat "$rt/xvfb.log" >&2
    exit 1
}
pids+=($XVFB_PID)
start=$(date +%s%N)
DISPLAY=$XVFB_DISPLAY QT_QPA_PLATFORM=xcb LIBGL_ALWAYS_SOFTWARE=1 SPECTRA_CONTACTS_PROBE=1 \
    "$qs" -p "$repo/shell/contacts-app.qml" >"$rt/window.log" 2>&1 &
pids+=($!)
for _ in $(seq 300); do
    grep -q "CONTACTS PROBE at drawn" "$rt/window.log" && break
    sleep 0.01
done
grep -q "CONTACTS PROBE at drawn" "$rt/window.log" || {
    echo "budget-probe: the window drew no list" >&2
    cat "$rt/window.log" >&2
    exit 1
}
sleep 1
awk -v s=$((start / 1000000)) '/CONTACTS PROBE at / {for (i = 1; i <= NF; i++) if ($i == "at") printf "%s %d ms; ", $(i + 1), $(i + 2) - s} END {print ""}' "$rt/window.log" |
    sed 's/; $//; s/^/budget-probe: steps: /'
ms=$(($(awk '/CONTACTS PROBE at drawn/ {print $NF; exit}' "$rt/window.log") - start / 1000000))
echo "budget-probe: first rows in $ms ms (budget $budget_ms)"
[ "$ms" -le "$budget_ms" ] || {
    echo "budget-probe: FAIL: the window took $ms ms" >&2
    exit 1
}
