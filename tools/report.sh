#!/usr/bin/env bash
# Writes macca-report.txt on a Linux server: what we need to understand a bug or a crash. Nothing is sent: read the file,
# then paste it in your issue. On Windows: tools\report.ps1.
#
#   bash tools/report.sh [folder of the server] [lines, 150 by default]
#
# Addresses, keys, identifiers, e-mails, the name of this machine and of its user are removed. Names of players and
# messages written by scripts may remain: remove them yourself.
set -u
export LC_ALL=C.UTF-8
data=${1:-}; lines=${2:-150}
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
[ -z "$data" ] || [ -d "$data" ] || { echo "Folder not found: $data" >&2; exit 1; }
case $lines in '' | *[!0-9]*) echo "Not a number of lines: $lines" >&2; exit 1 ;; esac

hide_private() {
  HIDE="${HOME:-}
$(id -un 2>/dev/null)
$(uname -n 2>/dev/null)" perl -CSD -pe '
    BEGIN { @own = grep { length($_) >= 3 && $_ ne "root" && $_ ne "/root" } split /\n/, $ENV{HIDE}; }
    for my $o (@own) { s/\Q$o\E/<me>/gi; }
    s/[\w.+-]+@[\w-]+\.[\w.-]+/<e-mail>/g;
    s/\bmacca:[0-9a-f]{32}\b/macca:<identifier>/gi;
    s/(?<![0-9a-f])[0-9a-f]{40,}(?![0-9a-f])/<key>/gi;
    s/(?<![\d.])(?!127\.0\.0\.1(?!\d))(?!0\.0\.0\.0(?!\d))(?:\d{1,3}\.){3}\d{1,3}(?![\d.]*\d)/<address>/g;
    s/(?<![0-9a-z:])(?:[0-9a-f]{1,4}:){3,7}(?::?[0-9a-f]{1,4})(?![0-9a-z:])/<address>/gi;
  '
}

last() { find "$1" -maxdepth 1 -type f -name "$2" -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-; }

report() {
  echo "Macca: commit $(git -C "$repo" rev-parse --short --verify -q HEAD 2>/dev/null || echo unknown), SDK $(grep -m1 -o '"version": *[0-9]*' "$repo/sdk.json" | grep -o '[0-9]*$')"
  echo "Linux: $( (. /etc/os-release && echo "$PRETTY_NAME") 2>/dev/null || echo unknown), kernel $(uname -r), $(ldd --version 2>/dev/null | head -n 1)"
  echo "Processor: $(grep -m1 '^model name' /proc/cpuinfo 2>/dev/null | cut -d: -f2- | sed 's/^ *//')"
  awk '/^MemTotal/{t=$2} /^MemAvailable/{a=$2} END{printf "Memory: %.0f GB, %.0f GB free\n", t/1048576, a/1048576}' /proc/meminfo 2>/dev/null
  command -v rustc >/dev/null && echo "Rust: $(rustc --version)"
  [ -n "$data" ] || return 0
  local file
  for file in "$(last "$data/logs/crashes" 'crash-*.txt')" "$(last "$data/logs" 'server-*.log')"; do
    [ -n "$file" ] || continue
    printf '\n--- %s, last %s lines ---\n' "$(basename "$file")" "$lines"
    tail -n "$lines" -- "$file"
  done
}

command -v perl >/dev/null || { echo "perl is needed, to remove private details from the report." >&2; exit 1; }
# Nothing is written if the private details could not be removed.
set -o pipefail
text=$(report | hide_private) || { echo "The report could not be written." >&2; exit 1; }
printf '%s\n' "$text" > macca-report.txt || exit 1
echo "Written: $(pwd)/macca-report.txt"
echo "Read it before you send it: names of players may remain."
