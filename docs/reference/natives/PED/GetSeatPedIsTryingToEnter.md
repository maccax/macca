---
name: GetSeatPedIsTryingToEnter
kind: native
category: PED
status: experimental
confidence: strong
---

# GetSeatPedIsTryingToEnter

Returns the vehicle seat the ped is trying to enter.

```lua
GetSeatPedIsTryingToEnter(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Target seat index, or -3 when unavailable.

## Notes

Client only. Crashes the game on a crowd ped that has no task data (read of a null pointer): call it only for players or peds you created.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering
