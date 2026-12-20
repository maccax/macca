---
name: SetPedCoordsKeepVehicle
kind: function
category: PED
status: stable
confidence: verified
---

# SetPedCoordsKeepVehicle

Moves a ped, with their vehicle when they are in one.

```lua
SetPedCoordsKeepVehicle(ped: Ped, x: number, y: number, z: number): void
```

## Parameters

- `ped` (Ped): The ped.
- `x` (number): X world coordinate.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate.

## Returns

No return value.

## Notes

Client only. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
SetPedCoordsKeepVehicle(PlayerPedId(), 120.0, -40.0, 8.0)
```

See also: SetEntityCoords
