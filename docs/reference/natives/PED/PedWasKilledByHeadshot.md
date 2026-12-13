---
name: PedWasKilledByHeadshot
kind: native
category: PED
status: experimental
confidence: strong
---

# PedWasKilledByHeadshot

Checks whether a headshot killed the ped.

```lua
PedWasKilledByHeadshot(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if a headshot killed the ped, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
