---
name: BlockPickupFromPlayerCollection
kind: native
category: OBJECT
status: stable
confidence: strong
---

# BlockPickupFromPlayerCollection

Controls whether the player can collect this pickup.

```lua
BlockPickupFromPlayerCollection(pickup: Entity, blocked: boolean): void
```

## Parameters

- `pickup` (Entity): Pickup record returned by creation. Its visible object can be retrieved separately.
- `blocked` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- pickup: what CreatePickup gave.
BlockPickupFromPlayerCollection(pickup, true)
```
