---
name: CanPedHearTargetPed
kind: native
category: PED
status: experimental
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

Client only.

See also: DoesEntityExist, IsEntityAPed
