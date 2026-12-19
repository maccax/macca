---
name: GetSeatPedIsUsing
kind: native
category: PED
status: stable
confidence: verified
---

# GetSeatPedIsUsing

Returns the seat occupied by a ped. The driver uses -1, the first passenger uses 0, and the no-vehicle path returns -3.

```lua
GetSeatPedIsUsing(ped: Ped): integer
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Occupied seat index, or -3 on the no-vehicle path.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSeatPedIsUsing(PlayerPedId()))
```

See also: IsPedInVehicle, IsPedInAnyVehicle, SetPedIntoVehicle, GetVehiclePedIsEntering, IsPedSittingInVehicle
