---
name: SetVehiclePrimarySeatIndex
kind: native
category: AUDIO
status: stable
confidence: verified
---

# SetVehiclePrimarySeatIndex

Changes the primary vehicle seat if both the old and new seats are empty. Positive values are ignored.

```lua
SetVehiclePrimarySeatIndex(vehicle: Vehicle, seatIndex: integer): void
```

## Parameters

- `vehicle` (Vehicle): Existing vehicle.
- `seatIndex` (integer): Minus one for the first seat and zero for the second.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehiclePrimarySeatIndex(GetVehiclePedIsUsing(PlayerPedId()), 0)
```
