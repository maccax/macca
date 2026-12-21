---
name: ResetEntityMaxHealth
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ResetEntityMaxHealth

Restores the calculated maximum health for an entity. Vehicles are skipped.

```lua
ResetEntityMaxHealth(entity: Entity): void
```

## Parameters

- `entity` (Entity): Valid world entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetEntityMaxHealth(PlayerPedId())
```
