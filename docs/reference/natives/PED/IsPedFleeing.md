---
name: IsPedFleeing
kind: native
category: PED
status: experimental
confidence: strong
---

# IsPedFleeing

Checks whether the ped is fleeing.

```lua
IsPedFleeing(ped: Ped): boolean
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.

## Returns

true if the ped is fleeing, otherwise false.

## Notes

Client only.

See also: SetPedFleeAttributes
