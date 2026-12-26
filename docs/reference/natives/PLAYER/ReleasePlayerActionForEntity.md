---
name: ReleasePlayerActionForEntity
kind: native
category: PLAYER
status: stable
confidence: strong
---

# ReleasePlayerActionForEntity

Releases one player action reference for the specified entity. The last release removes the entry.

```lua
ReleasePlayerActionForEntity(actionCode: Hash, entity: Entity): void
```

## Parameters

- `actionCode` (Hash): Key of the action associated with the target.
- `entity` (Entity): Live entity handle.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ReleasePlayerActionForEntity(actionCode, PlayerPedId())
```
