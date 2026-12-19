---
name: DoesPickupExist
kind: native
category: OBJECT
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesPickupExist(pickup))
```

See also: CreatePickup, DoesPickupObjectExist, GetPickupObject
