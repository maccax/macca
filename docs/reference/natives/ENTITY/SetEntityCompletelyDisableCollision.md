---
name: SetEntityCompletelyDisableCollision
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityCompletelyDisableCollision

Changes the collision state using the complete-suppression path.

```lua
SetEntityCompletelyDisableCollision(entity: Entity, collisionEnabled: boolean, keepPhysics: boolean): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Seen in the game: 0, 1.
- `keepPhysics` (boolean): When disabling collision on an object, true preserves the active physics component. False allows it to be deactivated. Seen in the game: 0.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetEntityCompletelyDisableCollision(PlayerPedId(), true, true)
```

See also: SetEntityCollision, GetEntityCollisionDisabled, DetachEntity
