---
name: GetInteriorEntitySetEntities
kind: native
category: PERSCHAR
status: experimental
confidence: strong
---

# GetInteriorEntitySetEntities

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a managed list of entities in the requested interior set or a null reference.

```lua
GetInteriorEntitySetEntities(interiorId: uint32, setKey: Hash): int64
```

## Parameters

- `interiorId` (uint32): Validated packed interior ID.
- `setKey` (Hash): Key of the entity set in this interior.

## Returns

Returns a managed list of entities in the requested interior set or a null reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- interiorId: validated packed interior ID
-- setKey: key of the entity set in this interior
print(GetInteriorEntitySetEntities(interiorId, setKey))
```
