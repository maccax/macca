---
name: IsPlayerPlaying
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerPlaying

Checks whether the indexed player is in the playing state.

```lua
IsPlayerPlaying(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the indexed player is in the playing state, otherwise false.

## Notes

Client only.

See also: GetPlayerIndex
