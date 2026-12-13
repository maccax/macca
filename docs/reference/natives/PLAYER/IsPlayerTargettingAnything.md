---
name: IsPlayerTargettingAnything
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# IsPlayerTargettingAnything

Checks whether the player is targeting anything.

```lua
IsPlayerTargettingAnything(player: uint32): boolean
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().

## Returns

true if the player is targeting anything, otherwise false.

## Notes

Client only.

See also: GetPlayerIndex
