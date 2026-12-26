---
name: ReleaseEntityVisibilityTracking
kind: native
category: ENTITY
status: stable
confidence: strong
---

# ReleaseEntityVisibilityTracking

Cancels visibility tracking on a dynamic entity. An entity that does not exist is ignored.

```lua
ReleaseEntityVisibilityTracking(entity: Entity): void
```

## Parameters

- `entity` (Entity): Handle of the target entity.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleaseEntityVisibilityTracking(PlayerPedId())
```

See also: RequestEntityVisibilityTracking
