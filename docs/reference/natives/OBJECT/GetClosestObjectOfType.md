---
name: GetClosestObjectOfType
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# GetClosestObjectOfType

Returns the nearest matching object, or 0 if none qualifies.

```lua
GetClosestObjectOfType(position: vector3, radius: number, modelId: int64, scriptCheck: boolean): Object
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `scriptCheck` (boolean): True requires an additional check on the current script context.

## Returns

The nearest matching object, or 0 if none qualifies.

## Notes

Experimental client call.
