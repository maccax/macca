---
name: GetVehiclePedIsEntering
kind: native
category: PED
status: experimental
confidence: verified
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

Client only. 0 for a ped that is not getting in anywhere, a passer-by included.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, IsPedSittingInVehicle
