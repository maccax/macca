---
name: DoesPickupExist
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# DoesPickupExist

Tests whether the pickup record exists.

```lua
DoesPickupExist(pickup: Pickup): boolean
```

## Parameters

- `pickup` (Pickup): Pickup record returned by creation. Its visible object can be retrieved separately.

## Returns

True if the pickup record exists.

## Notes

Client only.

See also: CreatePickup, DoesPickupObjectExist, GetPickupObject
