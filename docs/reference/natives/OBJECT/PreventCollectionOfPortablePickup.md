---
name: PreventCollectionOfPortablePickup
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# PreventCollectionOfPortablePickup

Changes a portable pickup’s collection restriction.

```lua
PreventCollectionOfPortablePickup(pickup: Pickup, blocked: boolean, alternateCollection: boolean): void
```

## Parameters

- `pickup` (Pickup): Pickup record returned by creation. Its visible object can be retrieved separately.
- `blocked` (boolean): True suppresses the behaviour. False lifts the restriction.
- `alternateCollection` (boolean): Changes which of two collection restrictions the call updates.

## Returns

No return value.

## Notes

Experimental client call.
