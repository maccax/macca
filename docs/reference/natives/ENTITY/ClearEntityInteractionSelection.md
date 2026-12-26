---
name: ClearEntityInteractionSelection
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# ClearEntityInteractionSelection

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Resets an interaction selection associated with the entity.

```lua
ClearEntityInteractionSelection(entity: Entity): void
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ClearEntityInteractionSelection(PlayerPedId())
```
