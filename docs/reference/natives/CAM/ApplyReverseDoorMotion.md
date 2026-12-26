---
name: ApplyReverseDoorMotion
kind: native
category: CAM
status: experimental
confidence: strong
---

# ApplyReverseDoorMotion

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Applies the opposite-direction variant of a door motion request.

```lua
ApplyReverseDoorMotion(doorId: int64, value: number, option: boolean): void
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
ApplyReverseDoorMotion(doorId, value, option)
```
