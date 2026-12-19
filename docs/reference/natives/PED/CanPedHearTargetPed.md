---
name: CanPedHearTargetPed
kind: native
category: PED
status: stable
confidence: strong
---

# CanPedHearTargetPed

Checks whether the first ped can hear the target ped.

```lua
CanPedHearTargetPed(ped: Ped, targetPed: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `targetPed` (Ped): Other ped involved in the operation.

## Returns

true if the first ped can hear the target ped, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CanPedHearTargetPed(PlayerPedId(), PlayerPedId()))
```

See also: DoesEntityExist, IsEntityAPed
