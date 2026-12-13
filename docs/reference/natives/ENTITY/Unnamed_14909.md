---
name: Unnamed_14909
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14909

Applies a payload to an entity-associated record after resolving both the record and the entity.

```lua
Unnamed_14909(recordId: uint32, entity: Entity, data: bytes[16], optionA: boolean, optionB: boolean, mode: integer): boolean
```

## Parameters

- `recordId` (uint32): Identifier of the record to resolve.
- `entity` (Entity): World entity reference.
- `data` (bytes[16]): Payload supplied by the caller. Its complete field layout is unresolved.
- `optionA` (boolean): First switch. Its gameplay effect is unresolved.
- `optionB` (boolean): Second switch. Its gameplay effect is unresolved.
- `mode` (integer): Selects the processing branch.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14909` is a placeholder. An idea? Open an issue.
