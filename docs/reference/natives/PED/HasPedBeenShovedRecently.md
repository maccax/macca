---
name: HasPedBeenShovedRecently
kind: native
category: PED
status: experimental
confidence: strong
---

# HasPedBeenShovedRecently

Checks for a shove within a time window.

```lua
HasPedBeenShovedRecently(ped: Ped, windowMs: uint32): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `windowMs` (uint32): Look-back interval in milliseconds.

## Returns

true if a shove within a time window is detected, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
