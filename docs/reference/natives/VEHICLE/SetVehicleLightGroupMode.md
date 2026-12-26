---
name: SetVehicleLightGroupMode
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# SetVehicleLightGroupMode

Applies an indexed setting within one of four vehicle groups. Group indices greater than 3 are rejected.

```lua
SetVehicleLightGroupMode(vehicle: Vehicle, groupIndex: uint32, itemIndex: uint32, value: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle affected by the command.
- `groupIndex` (uint32): Group from 0 through 3.
- `itemIndex` (uint32): Selection from 0 through 2, replaced by zero above that range.
- `value` (integer): 32-bit integer. Its domain is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleLightGroupMode(GetVehiclePedIsUsing(PlayerPedId()), 0, 0, 0)
```
