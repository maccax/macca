# The network: macca-net and the server

What you need to know to work on the network. The exact values and messages are in the code, next to their tests.

- The player's program (`macca-net`) and the server talk over **QUIC**. The server proves who it is with its public key,
  the one in its `macca://` link.
- Ports: **30120 to 30139**.
- Both sides give their protocol number when they connect. The server refuses a number it does not speak, and says which
  side is too old.
- A player's identity is checked by the server when they arrive.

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
by default.
