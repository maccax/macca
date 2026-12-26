---
name: ApplyDoorMotion
kind: native
category: CAM
status: stable
confidence: strong
---

# ApplyDoorMotion

Applies a signed motion request to a compatible door.

```lua
ApplyDoorMotion(doorId: int64, value: number, option: boolean): void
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
ApplyDoorMotion(0, 1.0, true)
```
