---
name: GetPedSeeingRange
kind: native
category: PED
status: experimental
confidence: strong
---

# GetPedSeeingRange

Reads the ped’s sight range.

```lua
GetPedSeeingRange(ped: Ped): number
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Ped’s sight range.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
