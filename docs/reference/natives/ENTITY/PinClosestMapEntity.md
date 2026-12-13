---
name: PinClosestMapEntity
kind: native
category: ENTITY
status: experimental
confidence: probable
---

# PinClosestMapEntity

Returns a pin for the nearest matching map entity, or 0 if unavailable.

```lua
PinClosestMapEntity(modelId: int64, position: Entity, pinFlags: integer): integer
```

## Parameters

- `modelId` (int64): 64-bit model identifier. For substitutions, supply the original and replacement in that order.
- `position` (Entity): World position in metres, ordered x, y, z.
- `pinFlags` (integer): Search flags for the nearest matching map instance. Individual bits are unconfirmed. Observed values (11, 13, 15, 5, 9).

## Returns

A pin for the nearest matching map entity, or 0 if unavailable.

## Notes

Experimental client call.

See also: UnpinMapEntity, IsMapEntityPinned, GetPinnedMapEntity
