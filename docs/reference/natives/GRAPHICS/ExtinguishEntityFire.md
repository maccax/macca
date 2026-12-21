---
name: ExtinguishEntityFire
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ExtinguishEntityFire

Requests that the fire on the entity be put out with both options enabled. An additional effect is unconfirmed.

```lua
ExtinguishEntityFire(entity: Entity): void
```

## Parameters

- `entity` (Entity): Valid world entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ExtinguishEntityFire(PlayerPedId())
```
