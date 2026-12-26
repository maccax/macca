Macca server for Linux (x86-64, glibc 2.31 or newer: Debian 11, Ubuntu 20.04 and later)

Install, or update (stop the server first), as root
  mkdir -p /opt/macca-server/data
  tar -xzf macca-server-<version>-linux-x64.tar.gz --strip-components=1 -C /opt/macca-server
  The first time, create a user for the server (never run it as root). It owns data/ and nothing else: a flaw in a
  resource cannot change the program.
  useradd --system macca
  chown macca /opt/macca-server/data
  data/ is yours and is never in an archive: an update keeps your settings, keys and resources. Everything else in this
  folder (the program, resources/, template/) is replaced: do not change it, copy what you need into data/.

Start
  sudo -u macca /opt/macca-server/start.sh
                        creates data/ the first time, then starts the server. Type "quit" or press Ctrl+C to stop it.

Web console
  sudo -u macca /opt/macca-server/start.sh --console
                        gives a link to a page that shows the server, what it says and who is slow, and restarts it. The link
                        works once, for five minutes. The page only answers on this machine: from your own computer, first
                        open a tunnel to it, ssh -L 40120:127.0.0.1:40120 <this machine>, leave it open, then paste the link
                        in your browser there. "set console_port 0" in data/config_sv.cfg turns it off.
                        https://github.com/maccax/macca/blob/main/docs/server/console.md

Settings
  data/config_sv.cfg    the server: name, address, port. By default it only listens to this machine (127.0.0.1):
                        set network_bindAddress 0.0.0.0 to open it, and allow the port (30121 by default) in UDP and TCP.
  data/config_cl.cfg    what the server imposes on the players.
  data/permissions.cfg  who may do what.

Keys
  data/RECOVERY-KEY.txt written at the first start. Move it off this machine: it alone can name a new key for your server
                        after a theft. The console reminds you as long as it is here.
  data/keys/            the key of your server: back it up, and copy it when you change machine.
  https://github.com/maccax/macca/tree/main/docs/server says it all.

Resources
  data/resources/       yours. Nothing is installed by default: copy what you want from resources/ ([macca], [optional],
                        [examples]) and add "ensure <name>" to data/server.cfg.

Database (optional)
  data/secrets.cfg      set database_url "mysql://user:password@127.0.0.1:3306/name" for MariaDB or MySQL (apt install
                        mariadb-server), or postgresql://... for PostgreSQL. Type "database" in the console to try it. Sqlite needs nothing.

Voice machine (optional)
  start.sh --voice      on a machine of its own, carries the voices of your game servers and nothing else. Its settings are in
                        data/voice.cfg, its secret in data/secrets.cfg.
                        https://github.com/maccax/macca/blob/main/docs/server/voice.md

As a service
  macca-server.service is an example for systemd. Run the server as a user of its own, never as root. A service has no window
  to type in: the web console is its console.

In a container
  Keep data/ in a volume. Stopping the container stops the server properly.
  By default the server only listens to the container itself. To open it without changing a file:
  start.sh +exec server.cfg +set network_bindAddress 0.0.0.0
                        In this order: a +set after +exec wins over the files. Then publish the port, in UDP and TCP.
  Look in the console that each player has an address of their own. When they all have the same one, the limit on
  connection attempts counts them as a single player, and some cannot join.
