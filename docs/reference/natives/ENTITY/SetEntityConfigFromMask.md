---
name: SetEntityConfigFromMask
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# SetEntityConfigFromMask

Applies five configuration settings to an entity at once.

```lua
SetEntityConfigFromMask(entity: Entity, mask: uint32): void
```

## Parameters

- `entity` (Entity): Entity in the world.
- `mask` (uint32): Packed mask from 0 to 31 for the five settings.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- mask: packed mask from 0 to 31 for the five settings
SetEntityConfigFromMask(PlayerPedId(), mask)
```
