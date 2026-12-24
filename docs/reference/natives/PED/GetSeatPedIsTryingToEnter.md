---
name: GetSeatPedIsTryingToEnter
kind: native
category: PED
status: stable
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

Client only. Gives -3 for a ped that is not getting into a vehicle: Macca answers without calling the game, which would stop. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(GetSeatPedIsTryingToEnter(PlayerPedId()))
```

See also: IsPedInVehicle, IsPedInAnyVehicle, GetSeatPedIsUsing, SetPedIntoVehicle, GetVehiclePedIsEntering
