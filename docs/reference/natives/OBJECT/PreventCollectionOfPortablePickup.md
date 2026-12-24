---
name: PreventCollectionOfPortablePickup
kind: native
category: OBJECT
status: stable
confidence: strong
---

# PreventCollectionOfPortablePickup

Changes a portable pickup's collection restriction.

```lua
PreventCollectionOfPortablePickup(pickup: Entity, blocked: boolean, alternateCollection: boolean): void
```

## Parameters

- `pickup` (Entity): Pickup record returned by creation. Its visible object can be retrieved separately.
- `blocked` (boolean): True suppresses the behaviour. False lifts the restriction.
- `alternateCollection` (boolean): Changes which of two collection restrictions the call updates.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- pickup: what CreatePickup gave.
PreventCollectionOfPortablePickup(pickup, true, true)
```
