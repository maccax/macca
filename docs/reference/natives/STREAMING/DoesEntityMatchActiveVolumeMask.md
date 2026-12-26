---
name: DoesEntityMatchActiveVolumeMask
kind: native
category: STREAMING
status: stable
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

True if the entity meets at least one requested condition in an active volume.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesEntityMatchActiveVolumeMask(PlayerPedId(), 0))
```
