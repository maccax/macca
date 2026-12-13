---
name: CreateModelHide
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# CreateModelHide

Hides matching model instances in a region.

```lua
CreateModelHide(position: vector3, radius: number, modelId: int64, hideOption: boolean, extraHideOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `hideOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.
- `extraHideOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
