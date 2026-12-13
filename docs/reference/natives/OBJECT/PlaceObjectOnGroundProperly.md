---
name: PlaceObjectOnGroundProperly
kind: native
category: OBJECT
status: experimental
confidence: probable
---

# PlaceObjectOnGroundProperly

Attempts to place an object on the ground.

```lua
PlaceObjectOnGroundProperly(object: Object, groundOption: boolean, secondGroundOption: boolean): boolean
```

## Parameters

- `object` (Object): Handle of the world object. Fragment operations require a destructible object.
- `groundOption` (boolean): Ground placement switch. The independent effect is unconfirmed.
- `secondGroundOption` (boolean): Ground placement switch. The independent effect is unconfirmed.

## Returns

True if the placement succeeds.

## Notes

Experimental client call.
