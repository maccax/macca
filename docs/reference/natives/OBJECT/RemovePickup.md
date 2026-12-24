---
name: RemovePickup
kind: native
category: OBJECT
status: stable
confidence: strong
---

# RemovePickup

Removes the pickup from the world.

```lua
RemovePickup(pickup: Entity): void
```

## Parameters

- `pickup` (Entity): Pickup record returned by creation. Its visible object can be retrieved separately.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- pickup: what CreatePickup gave.
RemovePickup(pickup)
```

See also: CreatePickup, DoesPickupExist, DoesPickupObjectExist
