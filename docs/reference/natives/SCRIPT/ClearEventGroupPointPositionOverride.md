---
name: ClearEventGroupPointPositionOverride
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# ClearEventGroupPointPositionOverride

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Clears an event group point's position override and restores its original position when available.

```lua
ClearEventGroupPointPositionOverride(packedPoint: int64): void
```

## Parameters

- `packedPoint` (int64): Entry key in the low 32 bits and point index in the high 32 bits.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- packedPoint: entry key in the low 32 bits and point index in the high 32 bits
ClearEventGroupPointPositionOverride(packedPoint)
```
