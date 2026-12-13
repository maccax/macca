---
name: RemovePickup
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# RemovePickup

Removes the pickup from the world.

```lua
RemovePickup(pickup: Pickup): void
```

## Parameters

- `pickup` (Pickup): Pickup record returned by creation. Its visible object can be retrieved separately.

## Returns

No return value.

## Notes

Experimental client call.

See also: CreatePickup, DoesPickupExist, DoesPickupObjectExist
