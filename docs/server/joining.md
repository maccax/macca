# How players reach your server

A player types your address, clicks a link, or picks your server in their history. That is all they need: no key, no code to copy.

## Open it

By default the server only listens to your own PC. Once you have been through [this list](opening.md), in `config_sv.cfg`:

```
set network_bindAddress 0.0.0.0
set network_port 30130
```

Then let players in: an inbound firewall rule for that **UDP** port and, behind a home router, a UDP port forward to this machine. Macca only joins servers on ports 30120 to 30139.

The same port over TCP only serves `/info.json`, `/players.json` and `/dynamic.json`, for status bots and websites. Players do not need it.

## The address you give

| You have | Players type |
|---|---|
| An IP address, port 30130 | `51.77.10.4` |
| Another port | `51.77.10.4:30131` |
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

## When it is full

The launcher says so before starting the game, and offers to wait: the player gets in as soon as a slot frees up. There is nothing to set up. Slots are `network_maxPlayers`.

## Changing machine

Copy the whole server folder, `data/keys` included, and start it on the new machine only. Players see the same server. Without `data/keys` it is a new server to them, and each one gets a question.
