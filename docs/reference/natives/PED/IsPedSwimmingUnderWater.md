---
name: IsPedSwimmingUnderWater
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedSwimmingUnderWater

Checks whether the ped has reached full submersion.

```lua
IsPedSwimmingUnderWater(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true when the ped’s submersion level equals 1.0, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
