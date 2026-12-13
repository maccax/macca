---
name: FindAllAttachedCarriableEntities
kind: native
category: PED
status: experimental
confidence: probable
---

# FindAllAttachedCarriableEntities

Collects attached carryable entities in the supplied item set.

```lua
FindAllAttachedCarriableEntities(ped: Ped, itemSet: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `itemSet` (integer): Existing item-set identifier that receives the attached entities.

## Returns

No return value.

## Notes

Experimental.

See also: DoesEntityExist, IsEntityAPed
