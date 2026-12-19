---
name: SetDrawTargetEntryPercentage
kind: native
category: DRAW
status: experimental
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

Experimental client call.
