---
name: GetAssociatedEntityByCode
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetAssociatedEntityByCode

Looks up an associated entity by code. Code 2 is used to select a vehicle.

```lua
GetAssociatedEntityByCode(entity: Entity, lookupCode: uint32, option: boolean): Entity
```

## Parameters

- `entity` (Entity): World entity reference.
- `lookupCode` (uint32): Key used in the lookup.
- `option` (boolean): Switch that selects a processing path. Its gameplay meaning is unresolved.

## Returns

The logical result type is unresolved.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
