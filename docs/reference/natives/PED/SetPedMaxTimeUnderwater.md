---
name: SetPedMaxTimeUnderwater
kind: native
category: PED
status: experimental
confidence: probable
---

# SetPedMaxTimeUnderwater

Sets the maximum time the ped can spend underwater.

```lua
SetPedMaxTimeUnderwater(ped: Ped, timeLimit: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `timeLimit` (number): Time limit. Its unit and upper bound remain unconfirmed.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
