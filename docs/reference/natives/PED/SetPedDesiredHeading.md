---
name: SetPedDesiredHeading
kind: native
category: PED
status: experimental
confidence: verified
---

# SetPedDesiredHeading

Sets the direction the ped should face.

```lua
SetPedDesiredHeading(ped: Ped, heading: number): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `heading` (number): Desired world heading in radians, wrapped over one full turn (2π).

## Returns

No return value.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
