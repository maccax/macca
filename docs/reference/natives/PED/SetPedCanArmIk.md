---
name: SetPedCanArmIk
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCanArmIk

Controls arm inverse kinematics for the ped.

```lua
SetPedCanArmIk(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
