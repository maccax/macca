---
name: Unnamed_15380
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# Unnamed_15380

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Tests a code using the resolved entity and an optional character. The switch supplies the entity's world position when true and a zero position otherwise.

```lua
Unnamed_15380(entity: Entity, lookupCode: uint32, ped: Ped, useEntityPosition: boolean): boolean
```

## Parameters

- `entity` (Entity): World entity reference.
- `lookupCode` (uint32): Key used in the lookup.
- `ped` (Ped): Live character reference.
- `useEntityPosition` (boolean): True supplies the entity position. False supplies a zero vector.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_15380` is a placeholder. An idea? Open an issue.
