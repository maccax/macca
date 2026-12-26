---
name: ApplyDoorMotionRelativeToPoint
kind: native
category: CAM
status: stable
confidence: strong
---

# ApplyDoorMotionRelativeToPoint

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyDoorMotionRelativeToPoint(0, 1.0, true, GetEntityCoords(PlayerPedId()))
```
