---
name: IsPedTryingToEnterALockedVehicle
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedTryingToEnterALockedVehicle

Checks whether the ped is trying to enter a locked vehicle.

```lua
IsPedTryingToEnterALockedVehicle(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is trying to enter a locked vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Does nothing on a ped far from the player, or in a crowd: the game keeps only a sketch of it, and the F8 console says so.

## Example

```lua
print(IsPedTryingToEnterALockedVehicle(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
