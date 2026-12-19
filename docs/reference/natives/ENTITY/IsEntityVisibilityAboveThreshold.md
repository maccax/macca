---
name: IsEntityVisibilityAboveThreshold
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# IsEntityVisibilityAboveThreshold

Checks whether the estimated visible share of the entity exceeds the threshold. Visibility tracking must have produced data.

```lua
IsEntityVisibilityAboveThreshold(entity: Entity, threshold: number): boolean
```

## Parameters

- `entity` (Entity): World entity reference.
- `threshold` (number): Visibility threshold in percent. The observed comparison is strict.

## Returns

Boolean result of the operation.

## Notes

Experimental client call.
