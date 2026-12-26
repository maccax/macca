---
name: ApplyDoorMotionRelativeToPoint
kind: native
category: CAM
status: experimental
confidence: strong
---

# ApplyDoorMotionRelativeToPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies door motion in a direction determined by a world point.

```lua
ApplyDoorMotionRelativeToPoint(doorId: int64, value: number, option: boolean, origin: vector3): void
```

## Parameters

- `doorId` (int64): Full 64-bit door ID.
- `value` (number): Signed command value, unit unknown.
- `option` (boolean): Option stored with the command, exact effect unknown.
- `origin` (vector3): Reference point used to select the side of the door.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyDoorMotionRelativeToPoint(doorId, value, option, origin)
```
