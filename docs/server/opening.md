# Before you open your server

A server on your own PC trusts everybody. Go through this list before you set `network_bindAddress 0.0.0.0`.

| Check | Why | Where |
|---|---|---|
| The recovery key is off the machine, `data/keys` is backed up | After a theft, it is the only way to keep your players | [keys.md](keys.md) |
| Admins are named by their Macca identifier | An IP address is shared by a whole household, and it changes | `permissions.cfg` |
| `command.adminmenu` is given to your team only | It opens our admin menu (F6): the server asks for it each time, and nobody has it by default | `permissions.cfg` |
| The password of your database is in `secrets.cfg`, and nowhere else | `setr` sends a value to every player, and any resource can read a convar | `data` |
| Friends only? They are on a list, and you have seen somebody else refused | Your address is enough to join: it gets passed on | [below](#friends-only) |
| You trust every resource you installed | A server script can do everything the console can | `resources` |
| `server_devMode` is `0` | It restarts resources by itself when a file changes | `config_sv.cfg` |
| The [web console](console.md) needs nothing | It only listens on the machine itself. Open port 40120 in UDP only if you set `console_remote 1`, for admins who are not on the machine | `console_port` |
| The server does not run as administrator or root | A flaw in a resource stays inside one ordinary account | the machine |

## Giving someone admin rights

Ask them for their Macca ID, `macca:` and 32 characters. Their launcher shows it in **Settings > Macca account**, with a button to copy it, even before they have ever joined you. Once they are on your server,
`status` in its console shows it too. It is proven by their game, it is the same on every server, and another player cannot claim it. In `permissions.cfg`:

```
add_principal identifier.macca:0123456789abcdef0123456789abcdef group.admin
add_ace group.admin command allow
```

`add_ace group.mod command.kick allow` gives one command only. A refusal (`deny`) always wins.

Name your groups as you like, one per role in your team. A developer, for example, sees the events, the pages and the profile in [F8](../scripting/measuring.md), restarts a resource, and nothing else:

```
add_principal identifier.macca:fedcba9876543210fedcba9876543210 group.dev
add_ace group.dev command.eventmon allow
add_ace group.dev command.pagemon allow
add_ace group.dev command.profiler allow
add_ace group.dev command.restart allow
```

Then type `exec permissions.cfg` in the server's console. It counts at once, for the players already there too, and nothing restarts. To take a right back, remove its line and type it again.

## Friends only

Put this in a resource of your server:

```lua
-- server.lua
AddEventHandler('playerConnecting', function(name, setKickReason)
    if IsPlayerAceAllowed(source, 'join') then return end
    print(('%s is not on the list: %s'):format(name, table.concat(GetPlayerIdentifiers(source), ' ')))
    setKickReason('This server is for invited players. Give your Macca ID to its owner: you find it in your launcher, Settings > Macca account.')
    CancelEvent()
end)
```

Your friend copies their Macca ID in their launcher, **Settings > Macca account**, and gives it to you. Add this line to `permissions.cfg`, one for each person, with the whole ID (`macca:` included) after `identifier.`, type
`exec permissions.cfg`, and they can come in. You need yours too, and so does each admin: `command` does not give `join`.
If they forgot, let them try once: the server's console shows the ID of everybody it refused.

```
add_ace identifier.macca:0123456789abcdef0123456789abcdef join allow
```

Before you give your address, try both: a friend who is on the list comes in, then somebody who is not gets refused, and the console of the server says `is not on the list`. If it says nothing, they never reached
your server (the port is closed, or the address is wrong), and your list has not been tried.

## What is already on

You do not have to set any of this:
- connections are encrypted, and players check that they are on your server;
- one address cannot flood the door (`network_attemptsBurst`, `network_attemptsPerMinute`);
- `/players.json` shows names and pings, not addresses nor identifiers, unless you ask for them (`web_showAddresses`, `web_showIdentifiers`);
- impossible positions sent by a player are dropped.

Nothing here bans or kicks anybody by itself. You decide, with `kick`, `ban`, `bans` and `unban`. If somebody attacks your server one day, or before they do: [attacks.md](attacks.md).

## The files your players download

- They come down in the launcher, before the game starts, and only what changed since the last visit. A download that is cut goes on from where it stopped.
- They travel over the port of the game, in UDP: nothing more to open. Macca measures what each player's line can carry, so a player far from you, or on a Wi-Fi that loses a few packets, still gets them at full speed.
- **They cannot be read.** On the way and on the player's disk, every file is encrypted. The keys only go to a player you have accepted
  ([`playerConnecting`](../reference/events/playerConnecting.md)), and stay in memory: somebody you refuse has nothing, except the resource of your [loading screen](../scripting/lua-api.md#loading-screen), which
  they see while they wait at the door. Your server's log says who received them. A player you accepted can still take from
  the memory of their own game what it shows them: no game can fully prevent that, so keep your real secrets in server scripts, which never leave your machine.
- The names of your resources and files can be read by anyone. To hide them, `set web_content 0`: players then download once their game is running.
- With many players or many gigabytes, let a file host send them instead of your server: [files.md](files.md).
- All downloads together stay under `network_fileBytesPerSecond` (16 MB per second), apart from the traffic of the game. Set it below the upload speed of a small link.

## If our services are down

Your server does not need us to run. It starts, loads its resources and lets players in even when our downloads and our list of versions do not answer. It asks again later by itself, and players already on
your server notice nothing.

## Keep a copy

Stop the server, copy the whole `data` folder, start it again: a database copied while the server writes in it may not open any more. Back up your own database too, if you have one. A backup on the same machine disappears with it.
