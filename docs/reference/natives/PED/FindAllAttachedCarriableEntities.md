---
name: FindAllAttachedCarriableEntities
kind: native
category: PED
status: stable
confidence: verified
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local set = CreateItemSet(true)
FindAllAttachedCarriableEntities(PlayerPedId(), set)
```

See also: DoesEntityExist, IsEntityAPed
