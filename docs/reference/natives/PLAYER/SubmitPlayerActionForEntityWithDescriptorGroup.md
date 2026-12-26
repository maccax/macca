---
name: SubmitPlayerActionForEntityWithDescriptorGroup
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SubmitPlayerActionForEntityWithDescriptorGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits an action with three sets of parameters on an entity or its initial position.

```lua
SubmitPlayerActionForEntityWithDescriptorGroup(player: uint32, target: Entity, actionId: integer, tripleAction: int64, extraAction: int64, followTarget: boolean, secondaryPoint: vector3, relatedEntity: Entity, actionChannel: integer, actionScalar: number, trackingOffset: vector3): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `target` (Entity): Live target entity.
- `actionId` (integer): Player action ID.
- `tripleAction` (int64): Required managed reference with three references to 12-byte settings in its 24-byte payload.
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
SubmitPlayerActionForEntityWithDescriptorGroup(player, target, actionId, tripleAction, extraAction, followTarget, secondaryPoint, relatedEntity, actionChannel, actionScalar, trackingOffset)
```
