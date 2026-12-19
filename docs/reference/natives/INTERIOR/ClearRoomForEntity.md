---
name: ClearRoomForEntity
kind: native
category: INTERIOR
status: stable
confidence: strong
---

# ClearRoomForEntity

Clears the entity's room assignment.

```lua
ClearRoomForEntity(entity: Entity): void
```

## Parameters

- `entity` (Entity): Live world entity whose state is queried or changed.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearRoomForEntity(PlayerPedId())
```
