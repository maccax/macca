---
name: DetachEntity
kind: native
category: ENTITY
status: stable
confidence: verified
---

# DetachEntity

Detaches the child from its parent and applies the release options.

```lua
DetachEntity(entity: Entity, dynamic: boolean, collisionEnabled: boolean = true): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `dynamic` (boolean): True requests dynamic behaviour. False clears it. Observed values (0, 1).
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Observed values (1).

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DetachEntity(PlayerPedId(), true)
```

See also: SetEntityCompletelyDisableCollision, IsEntityAttached, SetEntityAsMissionEntity
