---
name: IsPedDrunk
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedDrunk

Checks whether the ped is intoxicated.

```lua
IsPedDrunk(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is intoxicated, otherwise false.

## Notes

Client only.

See also: SetPedDrunkness
