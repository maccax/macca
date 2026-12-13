---
name: SetPedCanPlayAmbientAnims
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedCanPlayAmbientAnims

Controls whether the ped can play ambient animations.

```lua
SetPedCanPlayAmbientAnims(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
