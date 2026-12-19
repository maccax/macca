---
name: IsPedDoingDriveby
kind: native
category: PED
status: stable
confidence: strong
---

# IsPedDoingDriveby

Checks whether a drive-by task is active, including between shots.

```lua
IsPedDoingDriveby(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is shooting from a vehicle, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsPedDoingDriveby(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
