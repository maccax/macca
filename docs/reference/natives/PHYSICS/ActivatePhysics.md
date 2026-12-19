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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ActivatePhysics(PlayerPedId())
```
