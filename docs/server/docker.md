# In a container

The Linux archive runs in a container as it is. This page was followed word for word on a new Ubuntu 24.04, with Docker Engine 29 and Compose 5. Real games joined that server, received its files, and two players heard each other through [the voice machine](#the-voice-machine).
Not tried yet: Docker Desktop, Docker without root, IPv6.

New to Docker? Take [the ordinary way](installing.md#on-linux) first: there is less to learn. The commands below have no `sudo` in front of `docker`: they need the step of its guide named
[post-installation](https://docs.docker.com/engine/install/linux-postinstall/). Without it, they answer `permission denied`.

## The image

In a new folder, put `macca-server-<version>-linux-x64.tar.gz` ([where it is, and how to check it](installing.md#on-linux)), one version only, and a file named `Dockerfile`:

```dockerfile
FROM debian:13-slim
ADD macca-server-*-linux-x64.tar.gz /
RUN mv /macca-server-* /server && mkdir -p /server/data
USER 10010:10010
WORKDIR /server/data
ENTRYPOINT ["/server/start.sh"]
```

Then `compose.yaml`:

```yaml
services:
  macca:
    build: .
    stdin_open: true
    tty: true
    restart: unless-stopped
    stop_grace_period: 30s
    logging: { driver: local }
    read_only: true
    cap_drop: [ALL]
    security_opt: ["no-new-privileges:true"]
    tmpfs: ["/tmp"]
    command: ["+exec", "server.cfg", "+set", "network_bindAddress", "0.0.0.0"]
    volumes:
      - { type: bind, source: ./data, target: /server/data, bind: { create_host_path: false } }
    ports: ["30121:30121/udp", "30121:30121/tcp"]
```

The first start opens your server to everybody who has its address. Read [opening.md](opening.md) first, or leave the line `ports` out until you have.

Then start it:

```
mkdir data && sudo chown 10010:10010 data
docker compose up -d --build
docker compose logs -f
```

`data` fills itself the first time: your settings, your key, your resources. Move `RECOVERY-KEY.txt` off the machine ([why](keys.md)).

**Moving from another machine?** Your server keeps its key, its players and its bans if its `data` comes along, before the first `up`:

1. On the old machine, stop the server with `quit`, and do not start it again.
2. Copy its whole `data` folder next to `compose.yaml`, in place of the `mkdir`. The Windows installer names it `server-data`: call it `data` here.
3. `sudo chown -R 10010:10010 data`, then `docker compose up -d --build`.

If your settings have a `network_port` other than 30121, write it everywhere in `ports`, for example `"30170:30170/udp"`. Otherwise the server runs, and nobody can join.

## Why these lines

| Line | Why |
|---|---|
| `command` | By default the server only listens to the container itself: nobody comes in, and nothing says why. `+exec` first: what follows wins over the files |
| `ports`, twice | the game and the files of your players in UDP; in TCP, the web: status pages, a file host, and the files of players still in 0.7 |
| `create_host_path: false` | Without your `data` folder, it does not start. Docker would make an empty one, and your server would begin again with another key, a stranger to its players |
| `stop_grace_period` | The server saves and closes your resources before it stops. Docker cuts it after ten seconds unless you say so |
| `stdin_open`, `tty` | What you type reaches the server |
| `logging` | Docker keeps everything the server says, without a limit, until the disk is full. With `local`, 100 MB at most. The server has its own files, in `data/logs` |
| `read_only`, `cap_drop`, and `USER` in the `Dockerfile` | A flaw in a resource only reaches `data` |

## Every day

- **A command**: `docker compose attach macca`, then type it as in the window of the server. Leave with Ctrl+P, then Ctrl+Q.
- **Stop it**: `docker compose stop`. `quit` and Ctrl+C send your players away too, but Docker starts the server again at once.
- **Your settings and your resources** belong to the account of the container: `sudo nano data/config_sv.cfg`. After you copy a resource there, `sudo chown -R 10010:10010 data`.
- **The web console** only answers inside the container. From your launcher, it is easier: `set console_remote 1`, `"40120:40120/udp"` in `ports`, and [the rights](console.md#from-another-computer-with-the-launcher). The port answers in a container; we have not opened
  the page from a launcher there yet.
- **Update**: take the old archive out of the folder, put the new one, then `docker compose up -d --build`. With two archives, the build stops at the line `mv`. Your key, your settings and your resources stay in `data`.
  Going back to the version before works the same way, and leaves `data` as it is: the players and the money of today stay.
- **Back up `data`**: `docker compose stop`, copy the folder, `docker compose start`. Never copy it while the server runs: its databases may not open again. A snapshot of the whole disk, taken in one go, is fine without stopping.

## What you may see

- **Each player has an address of their own** in the console. Somebody who joins from the machine itself shows as `172.` something: that is Docker.
- **A server that freezes is started again inside the container**, in about a minute. Docker sees nothing of it.
- **Stopped from the web console, it stays stopped**, and the container still runs. A health check on the port of the game then says `unhealthy`. Docker does nothing with it, but a tool that restarts whatever is unhealthy undoes your stop.
- **After the machine lost its power**, the container starts by itself, in about a minute. Your players join again: their game waits for thirty seconds.
  If the power went during an update: [when it does not come back](#when-it-does-not-come-back).

## When it does not come back

- **The power went while you copied the new archive.** Copy it again: the one in the folder is cut. Then `docker compose up -d --build`.
- **The power went during an update.** Run `docker compose up -d --build` once more, twice if the first one only removes the old container. If `docker compose ps` still says `Restarting`, Docker kept a half-written image and uses it
  again each time: `docker compose build --no-cache`, then `docker compose up -d`.
- **The disk was full.** Make room, then `docker compose up -d --force-recreate`. `start` and `restart` can fail here, even with room again: Docker could not write down what happened. If you were updating, copy the archive again.

## The voice machine

The same image, with `command: ["--voice"]` and `ports: ["30122:30122/udp"]`: [voice.md](voice.md#a-machine-of-their-own). In `voice_server`, write the address your players can reach, never the name of the service.

The first time, it starts again and again and says `voice_key is missing`: this is expected. Write the secret in `data/secrets.cfg` (`sudo nano data/secrets.cfg`), then `docker compose restart`.
