---
name: GetPlayerServerId
kind: function
category: NETWORK
status: stable
confidence: verified
---

# GetPlayerServerId

Maps a local player index to its server ID.

```lua
GetPlayerServerId(player: integer): integer
```

## Parameters

- `player` (integer): Local player index. -1 is accepted by local-player lookups.

## Returns

Local player's server ID for its index or -1. Other indices return 0.

## Notes

Client only.

## Example

```lua
print(GetPlayerServerId(PlayerId()))
```

See also: GetPlayerFromServerId, PlayerId
