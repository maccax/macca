---
name: ClearEventGroupPointPositionOverride
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# ClearEventGroupPointPositionOverride

Clears an event group point's position override and restores its original position when available.

```lua
ClearEventGroupPointPositionOverride(packedPoint: int64): void
```

## Parameters

- `packedPoint` (int64): Entry key in the low 32 bits and point index in the high 32 bits.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearEventGroupPointPositionOverride(0)
```
