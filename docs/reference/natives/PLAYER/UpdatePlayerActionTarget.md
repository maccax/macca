---
name: UpdatePlayerActionTarget
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# UpdatePlayerActionTarget

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates an active action target. A valid entity takes priority over the position. When actionScalar is outside the range from -π to π, the default of the definition is used.

```lua
UpdatePlayerActionTarget(player: uint32, position: vector3, relatedEntity: Entity, followTarget: boolean, actionChannel: integer, actionScalar: number, trackingOffset: vector3): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `position` (vector3): World position.
- `relatedEntity` (Entity): Related entity or null handle.
- `followTarget` (boolean): True to track the target, false to use its current position.
- `actionChannel` (integer): Selection key. Zero chooses the default key.
- `actionScalar` (number): Floating-point action parameter. Its role is not confirmed yet.
- `trackingOffset` (vector3): Offset for a tracked target. Zero targets the entity directly.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
UpdatePlayerActionTarget(player, position, relatedEntity, followTarget, actionChannel, actionScalar, trackingOffset)
```
