---
name: IsEntityTouchingModel
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# IsEntityTouchingModel

Tests whether the entity is touching an instance of the requested model.

```lua
IsEntityTouchingModel(entity: Entity, modelId: int64): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.

## Returns

True if the entity is touching an instance of the requested model.

## Notes

Experimental client call.
