# The network: macca-net and the server

What you need to know to work on the network. The exact values and messages are in the code, next to their tests.

- The player's program (`macca-net`) and the server talk over **QUIC**. The server proves who it is with its public key,
  the one in its `macca://` link.
- Ports: **30120 to 30139**.
- Both sides give their protocol number when they connect. The server refuses a number it does not speak, and says which
  side is too old.
- A player's identity is checked by the server when they arrive.

## The version of the game

The server chooses the version of the game it plays on (`server_gameVersion`). Today there is only one, `dev`.

- Before a session, the launcher asks the server (`macca-net --probe`): the server answers, then says its version in a second
  frame. An older program reads the first frame only; an older server does not send the second.
- The player's program says its own version when it arrives. With another one, the connection is closed with the reason
  `game version mismatch`, before anything is downloaded.
- A program older than 0.3.16 says nothing: it counts as the first version. The protocol number did not change.

## What lasts about a character

The server keeps what lasts about a character (its seat, its clothes, the rest of its appearance, whether a script hid it or made it see-through,
wet or sweaty) and tells it to every player who comes near. Each has its setting (`sync_appearance`, `sync_opacity`, `sync_moisture`). An older
program ignores a message it does not know: 0.3.1 and later still join each other.

## Two lanes

| Lane | What goes through it | If a packet is lost |
|---|---|---|
| Fast | positions of players and vehicles | nothing is sent again: the next one replaces it |
| Reliable | events of resources, arrivals, departures, seats, outfits, hits | it is sent again, in order |

The server checks what players send, and passes on only what is close enough to matter. Each player has a budget of data
per second; the server settings change it.

## Changing a message

1. A program of the version before must not break: an unknown message is ignored, never an error.
2. A change that older programs cannot survive raises the protocol number (`PROTOCOL`, in
   `server/crates/macca-network/src/lib.rs`). Talk about it in an issue first.
3. Add a test: an old message read by the new code, and a broken one refused.

## Public addresses of a server

`/info.json`, `/players.json` and `/dynamic.json`, over HTTP on the same port. They never give an address or an identifier
by default. `/info.json` gives the version of the game (`gameVersion`).
