---
name: AttachEntityToEntityPhysically
kind: native
category: ENTITY
status: experimental
confidence: guess
---

# AttachEntityToEntityPhysically

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies a physical attachment described by a structured attachment record.

```lua
AttachEntityToEntityPhysically(entity: Entity, attachmentData: in<AttachmentDescriptor>): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `attachmentData` (in<AttachmentDescriptor>): Address of an attachment descriptor read through byte 95. The field layout and ownership rules are incomplete.

## Returns

No return value.

## Notes

Native contract only. Lua cannot supply the required storage.

## Example

```lua
-- AttachEntityToEntityPhysically requires a structured native input.
```
