---
name: Unnamed_15470
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# Unnamed_15470

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a component by selector on the supplied entity and processes a descriptor.

```lua
Unnamed_15470(recordId: integer, entity: Entity, selector: integer, descriptor: input pointer): void
```

## Parameters

- `recordId` (integer): Identifier used to find the record.
- `entity` (Entity): Handle of the target entity.
- `selector` (integer): Selects the record to inspect.
- `descriptor` (input pointer): Data supplied by the caller. Its layout must be established. The observed memory access extends at least 8 bytes from the base.

## Returns

No return value.

## Notes

Experimental client call. The current Lua binding cannot represent the complete call.

Nobody knows its real name yet: `Unnamed_15470` is a placeholder. An idea? Open an issue.
