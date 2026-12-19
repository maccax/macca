---
name: AddEntityTrackingTrails
kind: native
category: ENTITY
status: stable
confidence: strong
---

# AddEntityTrackingTrails

Adds the entity to the tracking-trail system.

```lua
AddEntityTrackingTrails(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddEntityTrackingTrails(PlayerPedId())
```
