---
name: SetRemovePedNetworked
kind: native
category: PED
status: experimental
confidence: probable
---

# SetRemovePedNetworked

Schedules networked removal of a ped owned by the calling script.

```lua
SetRemovePedNetworked(ped: Ped, delayMs: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `delayMs` (integer): Removal delay in milliseconds. A negative input selects 5000. Other inputs retain the low 16 bits. Observed values include 0, 1000, 2000, 5000.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
