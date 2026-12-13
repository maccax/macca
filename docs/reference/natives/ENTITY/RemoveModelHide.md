---
name: RemoveModelHide
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# RemoveModelHide

Removes a matching model hide from the specified area.

```lua
RemoveModelHide(position: vector3, radius: number, modelId: int64, removeOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `removeOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
