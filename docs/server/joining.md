# How players reach your server

A player types your address, clicks a link, or picks your server in their history. That is all they need: no key, no code to copy.

## Open it

By default the server only listens to your own PC. Once you have been through [this list](opening.md), in `config_sv.cfg`:

```
set network_bindAddress 0.0.0.0
set network_port 30121
```

Then let players in:

- **The firewall of the PC**: allow that port in, in **UDP and TCP**. On Windows, *Open the port...* in the installer does it.
- **At home, your router too**: in its settings, often under "port forwarding", send UDP and TCP 30121 to the local address of the PC the server runs on. Type `ipconfig` in PowerShell on that PC: it is its IPv4 address, for example 192.168.1.20.
- **Give your friends your public address**, the one a site like "what is my IP" shows. Never `0.0.0.0`, which only means "listen everywhere", nor the local one.

Any port works: if your host gives you another one, put it in `network_port`.

On Windows, the last page of the installer offers to open the port. If it is still closed later, the home page of the [web console](console.md) says so, with a button: **Open the port**. Windows asks for your approval, on the PC of
the server. By hand, in PowerShell as administrator, with the path of your program:

```
$p = 'C:\path\to\artifacts\<version>\macca-server.exe'
'UDP', 'TCP' | ForEach-Object { New-NetFirewallRule -DisplayName "Macca Server - $_ in 30121" -Direction Inbound -Action Allow -Program $p -Protocol $_ -LocalPort 30121 }
```

UDP carries the game, and the files your players download before they enter ([opening.md](opening.md#the-files-your-players-download)). TCP is for the web: status bots read `/info.json`, `/players.json` and
`/dynamic.json`, and a [file host](files.md) takes your files. Without TCP, players lose nothing, except those still in 0.7: their files come that way.

## The address you give

| You have | Players type |
|---|---|
| An IP address, port 30121 | `203.0.113.10` |
| Another port | `203.0.113.10:30131` |
| A domain name | `play.example.com` |

A domain name is worth it: the day you change machines, you change one line in your DNS and nobody has anything to do.

**A name without a port, on a server that uses another one**: add an SRV record. Players type `play.example.com`, and land on 30131.

```
_macca._udp.play.example.com.   SRV   0 0 30131 machine1.example.com.
```

## A link

`macca://play.example.com` on your website or your Discord opens the launcher, which asks the player before joining. A link never starts a game by itself.

## What the launcher checks

On the first visit, the launcher remembers your server's key. On every other visit, it checks that the same server is answering. If somebody else answers at your address one day, the player is told before
anything starts. This is why [your server's keys](keys.md) are worth a backup.

A server that is still preparing its files says so: the launcher waits for them for up to ten minutes, instead of opening the game without them. Meanwhile, the console of the server says every ten seconds how far it is. Only the first start is long: prepared files are kept.

## When a player's Macca does not update

Their launcher writes what went wrong in `logs\launcher.log`, in its own folder: Settings, "Privacy", "Open the launcher folder". It is in English, whatever their language. Each line has its time and the reason: an address that never answered, a download
that stopped, a file Windows refused. It holds neither their name nor the path of their Windows folder, so they can give it to whoever helps them. Nothing is sent by itself, and it stays small: about 128 KB at most.

## When it is full

The launcher says so before starting the game, and offers to wait: the player gets in as soon as a slot frees up. There is nothing to set up. Slots are `network_maxPlayers`.

With a queue, such as [`macca-example-queue`](<../../server/resources/[examples]/macca-example-queue/modules/queue/sv_queue.lua>), the player waits in the launcher, with the game closed, and reads there
what your resource writes: their place in line, for example. Your files download meanwhile. When their turn comes, the game starts by itself, and their slot is kept for them:
`network_arrivalSeconds` says for how long, three minutes by default. `network_maxWaiting` says how many may wait, 64 by default.

The same goes for any resource that listens to [`playerConnecting`](../reference/events/playerConnecting.md): somebody your allow list refuses reads why in the launcher, without having started the game.

## When it restarts

The players have nothing to do. Their game closes, their launcher waits for your server, up to five minutes, and brings them back by itself. A server that fell, or lost its power, is waited for the same way; a player you kicked or
banned is not brought back.

A player who is doing something else is not interrupted: the icon of Macca flashes, with a sound, and the game starts when they come back to it. If a resource looks at who comes in, such as a queue, their slot is kept meanwhile, for `network_arrivalSeconds`.

With `macca-example-queue`, those who were playing keep their slot for a minute once the server is back, before those who were waiting. It writes who was there every half a minute: a crash only loses what changed since then.

## Changing machine

Copy the whole server folder, `data/keys` included, and start it on the new machine only. Players see the same server. Without `data/keys` it is a new server to them, and each one gets a question.
