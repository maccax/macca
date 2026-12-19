#!/bin/sh
# Starts the Macca server. The first time, creates data/ from template/ ; an existing data/ is never touched.
set -e
here="$(cd "$(dirname "$0")" && pwd)"
if [ ! -f "$here/data/server.cfg" ]; then
    mkdir -p "$here/data/resources"
    cp -n "$here"/template/*.cfg "$here/data/"
    echo "Settings created in $here/data: read config_sv.cfg (name, address, port) before opening the server to others."
fi
cd "$here/data"
exec "$here/macca-server" "$@"
