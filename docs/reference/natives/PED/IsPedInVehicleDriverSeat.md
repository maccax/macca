---
name: IsPedInVehicleDriverSeat
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedInVehicleDriverSeat

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the ped is the driver and the vehicle meets an additional unidentified condition.

```lua
IsPedInVehicleDriverSeat(ped: Ped, vehicleLive: Vehicle): boolean
```

## Parameters

- `ped` (Ped): Current ped handle.
- `vehicleLive` (Vehicle): Valid loaded vehicle.

## Returns

Checks whether the ped is the driver and the vehicle meets an additional unidentified condition.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
IsPedInVehicleDriverSeat(ped, vehicleLive)
```
