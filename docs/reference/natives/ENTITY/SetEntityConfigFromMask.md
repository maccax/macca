---
name: SetEntityConfigFromMask
kind: native
category: ENTITY
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityConfigFromMask(PlayerPedId(), 0)
```
