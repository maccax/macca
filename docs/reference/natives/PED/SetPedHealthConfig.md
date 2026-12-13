---
name: SetPedHealthConfig
kind: native
category: PED
status: experimental
confidence: strong
---

# SetPedHealthConfig

Assigns a health configuration to the ped.

```lua
SetPedHealthConfig(ped: Ped, healthConfigHash: Hash): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `healthConfigHash` (Hash): Identifier of a health configuration.

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
