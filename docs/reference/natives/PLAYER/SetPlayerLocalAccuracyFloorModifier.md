---
name: SetPlayerLocalAccuracyFloorModifier
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerLocalAccuracyFloorModifier

Adjusts the local player’s minimum accuracy modifier.

```lua
SetPlayerLocalAccuracyFloorModifier(player: uint32, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
