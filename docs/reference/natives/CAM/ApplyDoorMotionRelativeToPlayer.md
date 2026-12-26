---
name: ApplyDoorMotionRelativeToPlayer
kind: native
category: CAM
status: stable
confidence: strong
---

# ApplyDoorMotionRelativeToPlayer

Applies door motion using the player's side of the door.

```lua
ApplyDoorMotionRelativeToPlayer(doorId: int64, value: number, option: boolean): void
```

## Parameters

- `doorId` (int64): Full 64-bit door ID.
- `value` (number): Signed command value, unit unknown.
- `option` (boolean): Option stored with the command, exact effect unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ApplyDoorMotionRelativeToPlayer(0, 1.0, true)
```
