---
name: ReplaceEntityFlagMask
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# ReplaceEntityFlagMask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Replaces the entity flag mask with the supplied low 60 bits.

```lua
ReplaceEntityFlagMask(entity: Entity, mask: int64): void
```

## Parameters

- `entity` (Entity): Valid world entity.
- `mask` (int64): Complete mask with 60 usable bits.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ReplaceEntityFlagMask(entity, mask)
```
