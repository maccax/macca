---
name: ActivatePhysics
kind: native
category: PHYSICS
status: stable
confidence: strong
---

# ActivatePhysics

Activates physics for the supplied entity.

```lua
ActivatePhysics(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

No return value.

## Notes

Client and server. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
ActivatePhysics(PlayerPedId())
```
