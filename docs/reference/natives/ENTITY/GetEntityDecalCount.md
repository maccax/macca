---
name: GetEntityDecalCount
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityDecalCount

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Counts decals on the entity using an optional type and a threshold. Consecutive fragments of the same decal may count as one.

```lua
GetEntityDecalCount(entity: Entity, decalTypeOrAll: Hash, decalMinimum: number): uint32
```

## Parameters

- `entity` (Entity): Live entity handle.
- `decalTypeOrAll` (Hash): Decal type hash. Zero accepts all types.
- `decalMinimum` (number): Lower threshold compared to a value on each decal. Try zero first.

## Returns

Counts decals on the entity using an optional type and a threshold. Consecutive fragments of the same decal may count as one.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityDecalCount(entity, decalTypeOrAll, decalMinimum)
```
