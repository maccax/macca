#!/usr/bin/env bash
# Packs the server for Linux: package.sh <macca-server built for Linux> <output folder>
# Makes macca-server-<version>-linux-x64.tar.gz and its .sha256. Runs on Linux and in Git Bash; sends nothing.
# The rights of the files are set here: Windows does not keep them. data/ is never in the archive, so an update does not touch it.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; server="$(cd "$here/../.." && pwd)"
program="$1"; mkdir -p "$2"; out="$(cd "$2" && pwd)"
[ "$(head -c 4 "$program" | tail -c 3)" = ELF ] || { echo "not a Linux program: $program"; exit 1; }
# Nothing of the PC that built it goes out: a Windows path, or a personal folder.
paths="$(LC_ALL=C grep -aoE '[A-Z]:[\\/]+[A-Za-z0-9_.-]+[\\/][A-Za-z0-9_\\/. ~-]{0,40}|/home/[a-z0-9_-]+/\.(cargo|rustup)' "$program" | sort | uniq -c | sort -rn | head -3 || true)"
[ -z "$paths" ] || [ "${ALLOW_PATHS:-0}" = 1 ] || { echo "the program shows:"; echo "$paths"; exit 1; }
version="$(awk -F'"' '/^\[package\]/{p=1} p && /^version = /{print $2; exit}' "$server/Cargo.toml")"
name="macca-server-$version-linux-x64"; stage="$out/$name"
[ ! -e "$stage" ] || { echo "already there, remove it first: $stage"; exit 1; }
mkdir -p "$stage/template" "$stage/resources"
cp "$program" "$stage/macca-server"
text() { tr -d '\r' < "$1" > "$2"; }
for f in start.sh macca-server.service README.txt; do text "$here/$f" "$stage/$f"; done
# What the licenses of the libraries inside ask to give with the program.
for f in LICENSE.md THIRD_PARTY_NOTICES.md; do text "$server/../$f" "$stage/$f"; done
for f in config_sv.cfg config_cl.cfg permissions.cfg; do text "$server/template/$f" "$stage/template/$f"; done
# No resource by default: server.cfg stops before those of Macca.
tr -d '\r' < "$server/template/server.cfg" | awk '/^# Time, weather and population/{exit} {print}' > "$stage/template/server.cfg"
printf '# ensure my-resource\n# ensure [my-category]\n' >> "$stage/template/server.cfg"
# The resources that come with the server, the same as in the Windows installer.
(cd "$server/resources" && tar -cf - --exclude=interface --exclude=node_modules --exclude=.git --exclude=.gitignore --exclude=lieux.json \
    --exclude=places.json .) | tar -xf - -C "$stage/resources"
cd "$out"
common=(--owner=0 --group=0 --sort=name)
tar -cf "$name.tar" "${common[@]}" --mode=a=r,a+X,u+w --exclude="$name/macca-server" --exclude="$name/start.sh" "$name"
tar -rf "$name.tar" "${common[@]}" --mode=a=rx,u+w "$name/macca-server" "$name/start.sh"
gzip -9 -f "$name.tar"
sha256sum "$name.tar.gz" > "$name.tar.gz.sha256"
cat "$name.tar.gz.sha256"
