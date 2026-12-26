---
name: voice_server
kind: convar
set_with: set (server only)
default: (empty)
read_by: server
---

# voice_server

The voices go through another machine, which runs `macca-server --voice`: the game server no longer carries a single one. Both machines have the same `voice_key` in secrets.cfg. Each player receives this address as it is written: 127.0.0.1 or an address of your own network does not lead there from elsewhere. If that machine falls, the game goes on without voices. Read at launch.

## Values

"address:port", empty for this server

## Example

```cfg
set voice_server "voice.example.com:30122"
```
