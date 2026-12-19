---
name: IsPedJumpingOutOfVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedJumpingOutOfVehicle

Checks whether the ped is jumping out of a vehicle.

```lua
IsPedJumpingOutOfVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is jumping out of a vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedJumpingOutOfVehicle(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
