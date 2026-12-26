---
name: SetVehiclePrimarySeatIndex
kind: native
category: AUDIO
status: experimental
confidence: verified
---

# SetVehiclePrimarySeatIndex

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetVehiclePrimarySeatIndex(vehicle, seatIndex)
```
