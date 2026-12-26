---
name: SubmitPlayerActionForEntityWithDescriptor
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SubmitPlayerActionForEntityWithDescriptor

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits an action on an entity with one set of parameters. Tracking supports an offset on a moving target.

```lua
SubmitPlayerActionForEntityWithDescriptor(player: uint32, target: Entity, actionId: integer, singleAction: int64, extraAction: int64, followTarget: boolean, secondaryPoint: vector3, relatedEntity: Entity, actionChannel: integer, actionScalar: number, trackingOffset: vector3): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `target` (Entity): Live target entity.
- `actionId` (integer): Player action ID.
- `singleAction` (int64): Required managed reference to 12 bytes of action data.
- `extraAction` (int64): Optional managed reference with 24 bytes of extra action data.
- `followTarget` (boolean): True to track the target, false to use its current position.
- `secondaryPoint` (vector3): Preferred secondary point. Use zero for the related entity or the primary target.
- `relatedEntity` (Entity): Related entity or null handle.
- `actionChannel` (integer): Selection key. Zero chooses the default key.
- `actionScalar` (number): Floating-point action parameter. Its role is not confirmed yet.
- `trackingOffset` (vector3): Offset for a tracked target. Zero targets the entity directly.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SubmitPlayerActionForEntityWithDescriptor(player, target, actionId, singleAction, extraAction, followTarget, secondaryPoint, relatedEntity, actionChannel, actionScalar, trackingOffset)
```
