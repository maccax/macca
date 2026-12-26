---
name: SubmitPlayerActionForEntityByDefinition
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SubmitPlayerActionForEntityByDefinition

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a keyed action on an entity for the player. The other target may be a point or a second entity.

```lua
SubmitPlayerActionForEntityByDefinition(player: uint32, target: Entity, actionDefinition: Hash, secondaryPoint: vector3, secondaryEntity: Entity, actionChannel: integer): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `target` (Entity): Live target entity.
- `actionDefinition` (Hash): Nonzero key of an available action definition.
- `secondaryPoint` (vector3): Preferred secondary point. Use zero for the related entity or the primary target.
- `secondaryEntity` (Entity): Alternate target. An empty handle enables the secondary point.
- `actionChannel` (integer): Selection key. Zero chooses the default key.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SubmitPlayerActionForEntityByDefinition(player, target, actionDefinition, secondaryPoint, secondaryEntity, actionChannel)
```
