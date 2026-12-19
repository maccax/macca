---
name: WasPedSkeletonUpdated
kind: native
category: PED
status: stable
confidence: strong
---

# WasPedSkeletonUpdated

Checks whether the ped's skeleton was updated.

```lua
WasPedSkeletonUpdated(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped's skeleton was updated, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(WasPedSkeletonUpdated(PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
