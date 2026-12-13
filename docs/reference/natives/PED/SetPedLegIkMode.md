---
name: SetPedLegIkMode
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedLegIkMode

Selects a leg inverse-kinematics mode.

```lua
SetPedLegIkMode(ped: Ped, ikMode: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `ikMode` (integer): Leg IK mode, 0 through 3 inclusive. Individual mode names are unresolved.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
