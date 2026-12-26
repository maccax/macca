---
name: GetEntityDecalCount
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityDecalCount

Counts decals on the entity using an optional type and a threshold. Consecutive fragments of the same decal may count as one.

```lua
GetEntityDecalCount(entity: Entity, decalTypeOrAll: Hash, decalMinimum: number): uint32
```

## Parameters

- `entity` (Entity): Live entity handle.
- `decalTypeOrAll` (Hash): Decal type hash. Zero accepts all types.
- `decalMinimum` (number): Lower threshold compared to a value on each decal. Try zero first.

## Returns

The filtered decal count on the entity, possibly grouping consecutive fragments of the same decal.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityDecalCount(PlayerPedId(), decalTypeOrAll, 1.0))
```
