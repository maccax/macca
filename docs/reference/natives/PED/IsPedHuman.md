---
name: IsPedHuman
kind: native
category: PED
status: experimental
confidence: verified
---

# IsPedHuman

Checks whether the ped is human.

```lua
IsPedHuman(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is human, otherwise false.

## Notes

Client only.

See also: DoesEntityExist, IsEntityAPed
