---
name: Unnamed_15378
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_15378

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Combines an entity and a selected record in a script request. Seven bytes of the final block are consumed.

```lua
Unnamed_15378(firstCode: uint32, secondCode: uint32, recordId: uint32, entity: Entity, data: bytes[8]): void
```

## Parameters

- `firstCode` (uint32): First code of the lookup or association.
- `secondCode` (uint32): Second code of the lookup or association.
- `recordId` (uint32): Identifier of the record to resolve.
- `entity` (Entity): World entity reference.
- `data` (bytes[8]): Payload supplied by the caller. Its complete field layout is not known yet.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15378` is a placeholder. An idea? Open an issue.
