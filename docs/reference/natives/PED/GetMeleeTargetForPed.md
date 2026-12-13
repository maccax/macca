---
name: GetMeleeTargetForPed
kind: native
category: PED
status: experimental
confidence: strong
---

# GetMeleeTargetForPed

Returns the ped targeted in melee.

```lua
GetMeleeTargetForPed(ped: Ped): Ped
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the ped targeted by the melee action, or 0 if there is no target.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
