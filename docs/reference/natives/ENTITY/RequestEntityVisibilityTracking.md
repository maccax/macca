---
name: RequestEntityVisibilityTracking
kind: native
category: ENTITY
status: stable
confidence: strong
---

# RequestEntityVisibilityTracking

Requests visibility tracking for subsequent queries on the same entity.

```lua
RequestEntityVisibilityTracking(entity: Entity): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RequestEntityVisibilityTracking(PlayerPedId())
```

See also: FreezeEntityPosition, SetEntityCollision
