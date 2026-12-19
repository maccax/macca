---
name: SetDrawTargetEntryPercentage
kind: native
category: DRAW
status: stable
confidence: verified
---

# SetDrawTargetEntryPercentage

Sets the draw target's entry count from a percentage clamped between zero and one hundred. A nonempty target keeps at least one entry.

```lua
SetDrawTargetEntryPercentage(targetIndex: integer, percentage: number): void
```

## Parameters

- `targetIndex` (integer): Render target slot, 0 through 7. The sentinel -1 resolves to the empty identifier.
- `percentage` (number): Percentage clamped to the range from zero to one hundred.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetDrawTargetEntryPercentage(0, 1.0)
```
