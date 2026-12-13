---
name: CreateModelSwap
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# CreateModelSwap

Substitutes one model for another within a region.

```lua
CreateModelSwap(position: vector3, radius: number, originalModel: int64, replacementModel: int64, swapOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `originalModel` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `replacementModel` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `swapOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
