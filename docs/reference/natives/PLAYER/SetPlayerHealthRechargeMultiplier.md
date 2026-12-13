---
name: SetPlayerHealthRechargeMultiplier
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetPlayerHealthRechargeMultiplier

Sets the player's health recovery multiplier.

```lua
SetPlayerHealthRechargeMultiplier(player: uint32, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index returned by GetPlayerIndex().
- `multiplier` (number): Scaling factor for the quantity named by this function. 1 represents unit scale.

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
