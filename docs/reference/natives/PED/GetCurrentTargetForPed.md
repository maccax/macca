---
name: GetCurrentTargetForPed
kind: native
category: PED
status: experimental
confidence: strong
---

# GetCurrentTargetForPed

Returns the current target entity of the ped.

```lua
GetCurrentTargetForPed(ped: Ped): Entity
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Handle of the current combat target, or 0 if the ped has no target.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
