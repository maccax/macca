---
name: RemoveModelSwap
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# RemoveModelSwap

Removes a model substitution from the specified area.

```lua
RemoveModelSwap(position: vector3, radius: number, originalModel: int64, replacementModel: int64, removeOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `originalModel` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `replacementModel` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `removeOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
