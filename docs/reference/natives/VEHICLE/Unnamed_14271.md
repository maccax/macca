---
name: Unnamed_14271
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# Unnamed_14271

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Updates the flags selected by the input mask, setting or clearing each selected bit according to the switch.

```lua
Unnamed_14271(subject: bytes[16], mask: uint32, enabled: boolean): void
```

## Parameters

- `subject` (bytes[16]): 16-byte subject reference resolved by the service.
- `mask` (uint32): Bit mask supplied to the operation. Individual flag meanings are not known yet. Seen in the game: 8, 2, 1, 4.
- `enabled` (boolean): Switch passed to the operation. Seen in the game: 0, 1.

## Returns

No return value.

## Notes

Experimental client call.

Nobody knows its real name yet: `Unnamed_14271` is a placeholder. An idea? Open an issue.
