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

Target seat index, or −3 when unavailable.

## Notes

Client only.

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering
