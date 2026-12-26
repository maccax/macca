---
name: Unnamed_14270
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# Unnamed_14270

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets a door value between zero and one using mode four.

```lua
Unnamed_14270(doorId: int64, amount: number, enabled: boolean, option: uint32): void
```

## Parameters

- `doorId` (int64): Long door identifier obtained with GetDoorIdFromHash.
- `amount` (number): Value clamped between zero and one before storage.
- `enabled` (boolean): Switch passed to the operation, exact effect not confirmed yet.
- `option` (uint32): Additional one-byte option, zero observed.

## Returns

No return value.

Nobody knows its real name yet: `Unnamed_14270` is a placeholder. An idea? Open an issue.
