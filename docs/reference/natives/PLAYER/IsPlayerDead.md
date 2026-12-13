---
name: IsPlayerDead
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerDead

Checks whether the indexed player is dead.

```lua
IsPlayerDead(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the indexed player is dead, otherwise false.

## Notes

Client only.

See also: GetPlayerIndex
