---
name: DoesObjectOfTypeExistAtCoords
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# DoesObjectOfTypeExistAtCoords

Tests whether an object of the requested model meets the search criteria near the point.

```lua
DoesObjectOfTypeExistAtCoords(position: vector3, radius: number, modelId: int64, requireComponent: boolean): boolean
```

## Parameters

- `position` (vector3): World position in metres, ordered x, y, z.
- `radius` (number): Nonnegative distance in metres.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `requireComponent` (boolean): True adds a requirement for an additional object component. Its exact class is unconfirmed.

## Returns

True if an object of the requested model meets the search criteria near the point.

## Notes

Experimental client call.
