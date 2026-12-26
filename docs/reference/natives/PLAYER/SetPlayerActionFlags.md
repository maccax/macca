---
name: SetPlayerActionFlags
kind: native
category: PLAYER
status: experimental
confidence: verified
---

# SetPlayerActionFlags

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Adds flags to an action or replaces its whole mask.

```lua
SetPlayerActionFlags(actionScope: bytes[48], actionBits: uint32, replaceBits: boolean): void
```

## Parameters

- `actionScope` (bytes[48]): Nonzero action key at the start, optional entity at offset 4 and position at offset 32. Without an entity or position, uses the shared setting.
- `actionBits` (uint32): Action option mask to change. Keep to known combinations.
- `replaceBits` (boolean): True replaces all options. False adds the mask to the current options.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetPlayerActionFlags(actionScope, actionBits, replaceBits)
```
