---
name: DeletePropSet
kind: native
category: PROPSET
status: stable
confidence: verified
---

# DeletePropSet

Removes the supplied prop set.

```lua
DeletePropSet(propSet: Entity, deleteOption: boolean = false): void
```

## Parameters

- `propSet` (Entity): Reference of the instantiated prop set.
- `deleteOption` (boolean): True takes the things away at once; false frees the place and leaves them in the vehicle.

## Returns

No return value.

## Notes

Client only. Tried in the game on 24/12/2026 on the loads of three pick-up trucks. With true, the boxes and the bags go; a few posts stayed behind once.

## Example

```lua
-- propSet: what GetVehiclePropSet gave.
DeletePropSet(propSet, true)
```

See also: AddPropSetForVehicle, GetVehiclePropSet
