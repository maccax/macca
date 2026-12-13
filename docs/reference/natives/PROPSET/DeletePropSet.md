---
name: DeletePropSet
kind: native
category: PROPSET
status: experimental
confidence: probable
---

# DeletePropSet

Removes the supplied prop set.

```lua
DeletePropSet(propSet: PropSet, deleteOption: boolean): void
```

## Parameters

- `propSet` (PropSet): Reference of the instantiated prop set.
- `deleteOption` (boolean): Removal switch applied to an owned prop set. Its immediate or deferred effect is unconfirmed.

## Returns

No return value.

## Notes

Experimental client call.

See also: AddPropSetForVehicle, GetVehiclePropSet
