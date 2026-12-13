---
name: CreateModelHideExcludingScriptObjects
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# CreateModelHideExcludingScriptObjects

Hides matching model instances in an area while excluding script objects.

```lua
CreateModelHideExcludingScriptObjects(position: vector3, radius: number, modelId: int64, hideOption: boolean): void
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `hideOption` (boolean): Model-region option. Its effect across streaming or reload is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.
