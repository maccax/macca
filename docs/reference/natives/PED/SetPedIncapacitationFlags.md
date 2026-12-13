---
name: SetPedIncapacitationFlags
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedIncapacitationFlags

Changes the ped's incapacitation flags.

```lua
SetPedIncapacitationFlags(ped: Ped, flags: integer, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
