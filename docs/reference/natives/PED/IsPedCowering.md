---
name: IsPedCowering
kind: native
category: PED
status: experimental
confidence: verified
---

# IsPedCowering

Returns false on this version, including for a valid ped.

```lua
IsPedCowering(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

Always false on this version.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
