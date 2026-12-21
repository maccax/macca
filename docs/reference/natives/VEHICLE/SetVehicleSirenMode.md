---
name: SetVehicleSirenMode
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleSirenMode

Sets the vehicle siren mode. Ignores invalid modes.

```lua
SetVehicleSirenMode(vehicle: Vehicle, sirenMode: uint32, itemIndex: uint32, value: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or change.
- `sirenMode` (uint32): Mode from 0 to 5. Use zero to turn off.
- `itemIndex` (uint32): Selection from 0 to 2. Other values select zero.
- `value` (integer): Mode option. Range unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleSirenMode(GetVehiclePedIsUsing(PlayerPedId()), 0, 0, 0)
```
