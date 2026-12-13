---
name: SetAirDragMultiplierForPlayersVehicle
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SetAirDragMultiplierForPlayersVehicle

Adjusts air drag on the player’s vehicle.

```lua
SetAirDragMultiplierForPlayersVehicle(player: uint32, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index. The multiplier affects the vehicle currently associated with this player.
- `multiplier` (number): Air-drag factor, 1 through 50 inclusive. Values outside this range are ignored.

## Returns

No return value.

## Notes

Client only.

See also: GetPlayerIndex
