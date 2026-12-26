---
name: Unnamed_14178
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_14178

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Fills a writable record with an entity reference, profile fields and elapsed whole minutes between two calendar timestamps. Returns true when the data is available.

```lua
Unnamed_14178(entity: Entity, record: in/out pointer): boolean
```

## Parameters

- `entity` (Entity): Handle of the target entity.
- `record` (in/out pointer): Mutable storage in position 2. What exactly it is for is not known yet.

## Returns

Boolean. Returns true when the data is available.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

See also: GetEntityModel, GetEntityMaxHealth

Nobody knows its real name yet: `Unnamed_14178` is a placeholder. An idea? Open an issue.
