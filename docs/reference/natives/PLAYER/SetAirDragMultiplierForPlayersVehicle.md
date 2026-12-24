---
name: SetAirDragMultiplierForPlayersVehicle
kind: native
category: PLAYER
status: stable
confidence: strong
---

# SetAirDragMultiplierForPlayersVehicle

Adjusts air drag on the player's vehicle.

```lua
SetAirDragMultiplierForPlayersVehicle(player: uint32, multiplier: number): void
```

## Parameters

- `player` (uint32): Local player index. The multiplier affects the vehicle currently associated with this player.
- `multiplier` (number): Air-drag factor, 1 through 50 inclusive. Values outside this range are ignored.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAirDragMultiplierForPlayersVehicle(PlayerId(), 1.0)
```

See also: GetPlayerIndex
