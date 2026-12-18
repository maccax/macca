---
name: GetVehiclePedIsEntering
kind: native
category: PED
status: experimental
confidence: probable
---

# GetVehiclePedIsEntering

Looks up the vehicle the ped is entering. Returns zero when there is no target.

```lua
GetVehiclePedIsEntering(ped: Ped, targetFilter: boolean): Vehicle
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetFilter` (boolean): Switch passed to the entering-vehicle lookup. Both states occur. Its exact target distinction is unconfirmed. Observed values include false, true.

## Returns

Handle of the vehicle the ped is trying to enter, or 0 when unavailable.

## Notes

Experimental. Crashes the game on a crowd ped that has no task data (read of a null pointer): call it only for players or peds you created.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, IsPedSittingInVehicle
