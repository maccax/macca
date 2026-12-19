---
name: IsPedBeingJacked
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedBeingJacked

Checks whether another ped is pulling this ped out of a vehicle.

```lua
IsPedBeingJacked(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if another ped is pulling this ped out of a vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedBeingJacked(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
