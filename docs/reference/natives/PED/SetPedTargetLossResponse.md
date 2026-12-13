---
name: SetPedTargetLossResponse
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedTargetLossResponse

Selects how the ped responds to losing its target.

```lua
SetPedTargetLossResponse(ped: Ped, responseType: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `responseType` (integer): Response category to use after losing a target. Observed values include 0.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
