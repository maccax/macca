---
name: SubmitPlayerActionAtPositionWithDescriptorGroup
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# SubmitPlayerActionAtPositionWithDescriptorGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a player action at a fixed point with three sets of parameters and an optional secondary target.

```lua
SubmitPlayerActionAtPositionWithDescriptorGroup(player: uint32, primaryPoint: vector3, actionId: integer, tripleAction: int64, extraAction: int64, secondaryPoint: vector3, relatedEntity: Entity, actionChannel: integer, actionScalar: number): void
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.
- `primaryPoint` (vector3): Nonzero primary point in the world.
- `actionId` (integer): Player action ID.
- `tripleAction` (int64): Required managed reference with three references to 12-byte settings in its 24-byte payload.
- `extraAction` (int64): Optional managed reference with 24 bytes of extra action data.
- `secondaryPoint` (vector3): Preferred secondary point. Use zero for the related entity or the primary target.
- `relatedEntity` (Entity): Related entity or null handle.
- `actionChannel` (integer): Selection key. Zero chooses the default key.
- `actionScalar` (number): Floating-point action parameter. Its role is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SubmitPlayerActionAtPositionWithDescriptorGroup(player, primaryPoint, actionId, tripleAction, extraAction, secondaryPoint, relatedEntity, actionChannel, actionScalar)
```
