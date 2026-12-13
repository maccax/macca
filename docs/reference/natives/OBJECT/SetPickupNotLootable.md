---
name: SetPickupNotLootable
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# SetPickupNotLootable

Marks the pickup as unavailable or available for looting.

```lua
SetPickupNotLootable(pickup: Pickup, blocked: boolean): void
```

## Parameters

- `pickup` (Pickup): Pickup record returned by creation. Its visible object can be retrieved separately.
- `blocked` (boolean): True suppresses the behaviour. False lifts the restriction.

## Returns

No return value.

## Notes

Experimental client call.
