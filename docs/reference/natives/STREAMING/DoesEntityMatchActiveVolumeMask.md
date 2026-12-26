---
name: DoesEntityMatchActiveVolumeMask
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# DoesEntityMatchActiveVolumeMask

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the entity matches any requested condition in an active volume.

```lua
DoesEntityMatchActiveVolumeMask(entity: Entity, mask: uint32): boolean
```

## Parameters

- `entity` (Entity): Handle of an existing entity.
- `mask` (uint32): Mask of conditions to test.

## Returns

Checks whether the entity matches any requested condition in an active volume.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
DoesEntityMatchActiveVolumeMask(entity, mask)
```
