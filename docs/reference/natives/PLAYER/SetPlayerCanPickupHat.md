---
name: SetPlayerCanPickupHat
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerCanPickupHat

Controls whether the player can pick up a hat.

```lua
SetPlayerCanPickupHat(player: uint32, enabled: boolean): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
