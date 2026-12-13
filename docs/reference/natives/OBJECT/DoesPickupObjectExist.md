---
name: DoesPickupObjectExist
kind: native
category: OBJECT
status: experimental
confidence: strong
---

# DoesPickupObjectExist

Tests whether the world object associated with the pickup still exists.

```lua
DoesPickupObjectExist(pickup: Pickup): boolean
```

## Parameters

- `pickup` (Pickup): Pickup record returned by creation. Its visible object can be retrieved separately.

## Returns

True if the world object associated with the pickup still exists.

## Notes

Client only.

See also: CreatePickup, DoesPickupExist, GetPickupObject
