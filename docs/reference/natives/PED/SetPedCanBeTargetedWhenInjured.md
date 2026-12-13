---
name: SetPedCanBeTargetedWhenInjured
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCanBeTargetedWhenInjured

Controls targeting of the ped while injured.

```lua
SetPedCanBeTargetedWhenInjured(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
