---
name: DeletePropSet
kind: native
category: PROPSET
status: stable
confidence: strong
---

# DeletePropSet

Removes the supplied prop set.

```lua
DeletePropSet(propSet: Entity, deleteOption: boolean = false): void
```

## Parameters

- `propSet` (Entity): Reference of the instantiated prop set.
- `deleteOption` (boolean): Removal switch applied to an owned prop set. Its immediate or deferred effect is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- propSet: what GetVehiclePropSet gave.
DeletePropSet(propSet, true)
```

See also: AddPropSetForVehicle, GetVehiclePropSet
