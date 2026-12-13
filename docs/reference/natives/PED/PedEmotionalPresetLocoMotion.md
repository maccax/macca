---
name: PedEmotionalPresetLocoMotion
kind: native
category: PED
status: experimental
confidence: probable
---

# PedEmotionalPresetLocoMotion

Requests a locomotion preset with an optional target and expiry time.

```lua
PedEmotionalPresetLocoMotion(ped: Ped, presetHash: Hash, targetPed: Ped, durationMs: integer, flags: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `presetHash` (Hash): Identifier of the preset appropriate to this action. Observed values include 0x6E7A5CB7.
- `targetPed` (Ped): Other ped involved in the operation.
- `durationMs` (integer): Duration in milliseconds. -1 leaves the timed-expiry fields unset. Observed values include 10000, -1.
- `flags` (integer): Bit mask for this operation. The accepted combinations are only partially known. Observed values include 4.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
