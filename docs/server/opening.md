# Before you open your server

A server on your own PC trusts everybody. Go through this list before you set `network_bindAddress 0.0.0.0`.

| Check | Why | Where |
|---|---|---|
| The recovery key is off the machine, `data/keys` is backed up | After a theft, it is the only way to keep your players | [keys.md](keys.md) |
| Admins are named by their Macca identifier | An IP address is shared by a whole household, and it changes | `permissions.cfg` |
| `command.adminmenu` is given to your team only | It opens our admin menu (F6): the server asks for it each time, and nobody has it by default | `permissions.cfg` |
| Passwords are in `secrets.cfg`, and nowhere else | `setr` sends a value to every player, and any resource can read a convar | `data` |
| You trust every resource you installed | A server script can do everything the console can | `resources` |
| `server_devMode` is `0` | It restarts resources by itself when a file changes | `config_sv.cfg` |
| The server does not run as administrator or root | A flaw in a resource stays inside one ordinary account | the machine |

## Giving someone admin rights

Ask them to join, then type `status` in the server's console: each line shows the player's identifier, `macca:` and 32 characters. It is proven by their game, it is the same on every server, and
another player cannot claim it. In `permissions.cfg`:

```
add_principal identifier.macca:0123456789abcdef0123456789abcdef group.admin
add_ace group.admin command allow
```

`add_ace group.mod command.kick allow` gives one command only. A refusal (`deny`) always wins.

Then type `exec permissions.cfg` in the server's console. It counts at once, for the players already there too, and nothing restarts. To take a right back, remove its line and type it again.

## What is already on

You do not have to set any of this:
- connections are encrypted, and players check that they are on your server;
- one address cannot flood the door (`network_attemptsBurst`, `network_attemptsPerMinute`);
- `/players.json` shows names and pings, not addresses nor identifiers, unless you ask for them (`web_showAddresses`, `web_showIdentifiers`);
- impossible positions sent by a player are dropped.

Nothing here bans or kicks anybody by itself. You decide, with `kick`, `ban`, `bans` and `unban`. If somebody attacks your server one day, or before they do: [attacks.md](attacks.md).

## If our services are down

Your server does not need us to run. It starts, loads its resources and lets players in even when our downloads and our list of versions do not answer. It asks again later by itself, and players already on
your server notice nothing.

## Keep a copy

Back up the whole `data` folder, and your database if you have one. A backup on the same machine disappears with it.
