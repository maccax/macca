---
name: FakeSetPedLocoInjured
kind: native
category: PED
status: experimental
confidence: probable
---

# FakeSetPedLocoInjured

Applies an injured locomotion override.

```lua
FakeSetPedLocoInjured(ped: Ped, enabled: boolean, intensity: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include true.
- `intensity` (number): Strength of the effect. Observed values include 1, 0.8, 0.4.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
