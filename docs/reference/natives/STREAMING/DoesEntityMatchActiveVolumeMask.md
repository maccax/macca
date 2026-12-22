---
name: DoesEntityMatchActiveVolumeMask
kind: native
category: STREAMING
status: experimental
confidence: strong
---

# DoesEntityMatchActiveVolumeMask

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
