---
name: ResetEntityInteractionSettings
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ResetEntityInteractionSettings

Resets entity interaction settings if the component exists.

```lua
ResetEntityInteractionSettings(entity: Entity): void
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ResetEntityInteractionSettings(PlayerPedId())
```
