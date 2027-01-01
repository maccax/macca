# The network: macca-net and the server

What you need to know to work on the network. The exact values and messages are in the code, next to their tests.

- The player's program (`macca-net`) and the server talk over **QUIC**. The server proves who it is with its public key,
  the one in its `macca://` link.
- A player gives an address, or the whole link. With the address alone, the launcher asks for the key
  (`macca-net --probe` without `--key`) and the server proves it. The launcher keeps it once the player is in. If another
  key answers one day at the same address, it says so and asks before starting the game. A whole link says which key to
  expect. `macca-net` never joins without a key.
- The key of a server can be replaced. A recovery key, kept away from the machine, signs a deed for each key; the probe also
  sends these deeds (eight at most), and the launcher checks them. A new key named by the recovery key the launcher remembers
  is accepted without a question. For the person who runs the server: [keys](../server/keys.md).
- A name can lead to a machine and a port: an SRV record, `_macca._udp.play.example.com`. The server can move, the name stays.
- Too many attempts from one address: the address first proves that it receives (QUIC retry), then it is ignored. Packets
  forged with the address of someone else do not close the door to them. An IPv6 address counts by its /64 block.
- Port: **30121** when the address says none; otherwise the one of the server, whatever it is.
- **The game and the server can be updated separately** (since 0.8.2). When they connect, each one says what it speaks, and they take
  what they share: see [below](#what-both-sides-speak). Every version since 0.7.0 joins every other.
- A player's identity is checked by the server when they arrive.

## What both sides speak

Since 0.8.2, in `server/crates/macca-network/src/agreement.rs`.

- TLS picks `macca/1+announce`, which both offer first. A program before 0.8.2 does not offer it: everything then goes as before, with
  protocol 5.
- The player sends an announcement right behind the hello, and the server sends its own before any other answer, a refusal included. No
  round trip is added. It holds the oldest protocol spoken, the newest one, and 64 bits for what each side can do on top. What follows is
  skipped: a later version may say more.
- The connection uses the newest protocol that both speak. When there is none, the server closes and says which side is ahead; the
  launcher and the game tell the player whether the server is too recent or too old.
- It is chosen again at each connection, so a player who comes back after an update of either side is fine.
- **Nothing new is sent to a side that did not announce it.** Something added takes one of the 64 bits. `newest` only goes up when the old
  language is no longer enough, and `oldest` follows much later: it is the one that leaves players outside.
- Before each version, the new game joins the servers of every version in service, and the other way round:
  `server/crates/macca-net/tests/crossing.rs`.

## A player leaves

When a player leaves on their own, the server first reads what they sent before the connection closed, for ten seconds at most. Their slot
is free as soon as it closes. For your resources they are still there until `playerDropped`: `GetPlayers` counts them, then their character and
their entities go together. If they come back at once, their return is told after their departure.

## The version of the game

The server chooses the version of the game it plays on (`server_gameVersion`). Today there is only one, `dev`.

- Before a session, the launcher asks the server (`macca-net --probe`): the server answers, then says its version in a second
  frame. An older program reads the first frame only; an older server does not send the second. Since 0.5.8, a third one says how many players wait
  for a place, and how many more may. Since 0.8.1, a fourth one says that a resource looks at who arrives, and that a launcher may wait at the door with the game closed.
- The player's program says its own version when it arrives. With another one, the connection is closed with the reason
  `game version mismatch`, before anything is downloaded.
- A program older than 0.3.16 says nothing: it counts as the first version. The protocol number did not change.

## Waiting at the door, the game closed

Since 0.8.1. The protocol number is still 5, and nothing of this is sent to a server that did not say it knows it: there, the game starts first, as before.

- `macca-net --wait` arrives for the player as the game would, with the proof of their identity: same number, same `playerConnecting`, same place among `network_maxWaiting`. It receives no file, no key and nothing of
  the world. What the server writes for them (`deferrals.update`) is one line of its output, for the launcher to show.
- When nothing holds them back any more, the server says for how many seconds their slot is kept (`network_arrivalSeconds`): from then on, it counts as taken. The game comes with `--seat`.
- The game shows the token its launcher was given, and its own proof of the **same identity**, made on its own connection. The token alone is worth nothing, and it serves once. When the server refuses the pair (another identity, a token already used), the game arrives like any other.
- An identity waits once: the last one replaces the other. Somebody who already plays there does not wait.

## What lasts about a character

The server keeps what lasts about a character (its seat, its clothes, the rest of its appearance, whether a script hid it or made it see-through,
wet or sweaty) and tells it to every player who comes near. Each has its setting (`sync_appearance`, `sync_opacity`, `sync_moisture`). An older
program ignores a message it does not know, as long as the protocol number is the same.

## The files of a server

Since 0.7.0, the player downloads the files of a server before the game starts. All of it stays encrypted, and each file is checked against the
list the server signs.

- **Since 0.8.1, they come through the port of the game**, in UDP, the small files too. `macca-net --fetch` says hello with option 32, alone: the server counts nobody. It sends the signed list with an empty set of
  keys, then answers each request in its order: forty bytes, the fingerprint of a file and the byte where to go on. A server with `web_content 0`, or busy with too many downloads, says so and closes.
- An older server refuses that option: the launcher then takes the files over HTTP, as in 0.7. The list is at `/content` on the port of the server, a file at `/content/<first two characters>/<fingerprint>`.
  That way stays for players in 0.7 and for file hosts.
- The list may name file hosts (`web_contentMirrors`), tried first and in order, for the files of 64 KiB and more. Since 0.8.2, the small files, and what no
  host gives, come at the same time through the port of the game. The server is always the last one.
- A file it could not take before entering comes through the connection of the game, as before 0.7.0.
- **The keys only go to a player the server has accepted.** When a player connects, the server gives the signed list and the keys of the resource that
  shows the loading screen, and no other. Once they are accepted, just before `Welcome`, it sends all the keys in the event `macca:keys`: one byte (1 for
  the last piece, 0 otherwise), then a set of keys, 4,096 at most in a piece. A player who is refused only holds encrypted files.
- The network keeps this event to itself: neither the game nor a script sees it. Keys are never written to a disk, and the console of the server says who
  was given them.

## What the scripts of the players create for all

A script that creates a ped, a vehicle or an object with `network` set to `true` asks the server, which gives it a number or refuses it.
A program says what it can read (its reading level); these messages need level 9, which comes with 0.4.9.

| Type | Message | From | What it says |
|---|---|---|---|
| 56 | `SpawnScripted` | player | a ped, a vehicle or an object to create: a token, the resource, the model, the pose |
| 57 | `Spawned`, `SpawnRefused` | server | the answer: the number of the entity, or the reason of the refusal |
| 58 | `Control` | player | asks to simulate one of these entities |
| 59 | `Scripted` | server | the resource an entity comes from, after its `Create` |
| 60 | `Owner` | server | who simulates an entity now, or nobody |
| 61 | `ObjectAt` | both | where an object is: its place, its rotation, its opacity |
| 62 | `ObjectOn` | both | what an object is attached to: the carrier, the bone, the offset, the rotation |
| 63 | `Style` | both | the way of moving and the fastest pace a script gives to a player or to one of these peds (level 10) |
| 64 | `Frozen` | both | whether a script froze a player, one of these peds or a vehicle in place (level 11) |

- A ped or a vehicle is simulated by one player at a time. An object is not simulated: a player holds it and says what changes, 10 times a
  second at most.
- A player of an older version sees these entities like the others, creates none for all and never takes one over. An object someone carries
  stays, for them, where it was when they first saw it.
- Since 0.5.0, what a script puts on one of these peds is told too: the clothes, the opacity, the moisture and the animations go in the same
  messages as for a player, with the number of the ped. The server keeps them for those who arrive later. An older program ignores them.
- An older server does not answer: after 5 seconds, the entity stays with the player who created it.
- A place more than 50 km away on an axis, or that is not a number, is dropped on arrival, by the server and by the player (0.6.3). It holds for
  every message that has a place. A ped, a vehicle or an object to create there is refused, with the reason.

## Vehicles: their parts, and a parked one someone bumps into

| Type | Message | From | What it says |
|---|---|---|---|
| 65 | `VehicleParts` | both | the parts a script fitted or removed (level 12): the vehicle, how many of each on 8 bits, then 4 bytes per part |
| 66 | `Push` | player | their game has just moved this parked vehicle (level 13) |

`VehicleParts` came with 0.7.2, `Push` with 0.8.5. `macca-net` sends neither to an older server.

A vehicle that nobody simulates has just moved by more than 12 cm in the game of a player: they ask for it with `Push`. The server gives it,
with `Ownership`, to a player less than 40 m away who sees it, when nobody drives it and no script froze it, 20 times per second at most.
This player simulates it and the others see it move. Once it has been still for 0.8 s, they give it back with `Release`, and it is parked
there for everyone.

- The server parks it by itself when it has not moved by 25 cm for 3 seconds, when its poses stop coming, or when the player leaves, goes
  away or changes instance. Parked while it still falls, or more than 50 m below its place, it went through the map: it goes back.
- Bumping into a vehicle gives no right over it. This player says where it is and what its damage is, nothing else. The one who drove it last
  and the script that created it keep theirs.
- When someone takes the wheel, it is theirs. A driver who jumps out of a vehicle that still rolls sends `Push` first, and simulates it until
  it stops.
- The second bit of `Rules` says that the server allows it ([sync_pushVehicles](../reference/convars/sync_pushVehicles.md)). Without it, nothing
  is asked, and each game puts the vehicle back in its place.

## Big events, piece by piece

`TriggerLatentClientEvent` and `TriggerLatentServerEvent` (0.6.2) use an ordinary event, `macca:latent`, for each piece: the number of the sending, its whole length and
where the piece starts (three 32-bit integers, little-endian), then 16,384 bytes at most, enough for 50 ms at the speed asked. End to end, the pieces give the length of the
name of the event (16 bits), this name, then its arguments in msgpack. The code is in `crates/macca-resources/src/latent.rs`.

- The game says that it reads them with `reads:latent`, among the identifiers it gives when it arrives; the server, with an empty `macca:latent` right after its welcome.
- To an older program, the event goes in one block when it fits in an ordinary one. Otherwise it is not sent, and the console says so.
- On their way at the same time: 8 MiB to a player, 2 MiB from each player, 16 sendings from one side. When a piece is missing, or nothing new comes for a minute, the
  sending is forgotten.

## The files of a `stream/` folder

- The signed manifest of the content gives them their own kind (3), with their first 16 bytes: the game can list them without opening them. They have their own limits:
  256 MiB for one, 32 GiB for all.
- They are encrypted with a key of their own, `<resource>/stream`, which is not in the keys of the scripts. The server sends it right before `Welcome`, in the event
  `macca:streamKeys`, and again with each new content for a player who is already in. `macca-net` keeps this event for itself and tells the game where each file is
  ([link](link.md)).
- A program older than 0.6.2 refuses a manifest with this kind: a server with a `stream/` folder asks its players for 0.6.2.

## Two lanes

| Lane | What goes through it | If a packet is lost |
|---|---|---|
| Fast | positions of players and vehicles | nothing is sent again: the next one replaces it |
| Reliable | events of resources, arrivals, departures, seats, outfits, hits | it is sent again, in order |

The server checks what players send, and passes on only what is close enough to matter. Each player has a budget of data
per second; the server settings change it.

## Changing a message

1. A program of the version before must not break: an unknown message is ignored, never an error.
2. Something new takes a bit of the announcement, and is only sent to a side that has it. A change that older programs cannot
   survive raises the protocol number (`PROTOCOL`, in `server/crates/macca-network/src/lib.rs`). Talk about it in an issue first.
3. Add a test: an old message read by the new code, and a broken one refused.

## Public addresses of a server

`/info.json`, `/players.json` and `/dynamic.json`, over HTTP on the same port. They never give an address or an identifier
by default. `/info.json` gives the version of the game (`gameVersion`).
