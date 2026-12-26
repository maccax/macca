---
name: ApplyDoorMotion
kind: native
category: CAM
status: experimental
confidence: strong
---

# ApplyDoorMotion

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
ApplyDoorMotion(doorId, value, option)
```
