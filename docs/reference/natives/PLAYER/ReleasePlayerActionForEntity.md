---
name: ReleasePlayerActionForEntity
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# ReleasePlayerActionForEntity

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ReleasePlayerActionForEntity(actionCode, entity)
```
