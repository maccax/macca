---
name: DeleteVehicle
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# DeleteVehicle

Removes the vehicle and clears the original vehicle reference.

```lua
DeleteVehicle(vehicleRef: inout<Vehicle>): void
```

## Parameters

- `vehicleRef` (inout<Vehicle>): Writable 16-byte vehicle reference. Deletion clears it.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The caller must own a writable vehicle reference. Deletion clears both words of that reference.

## Example

```lua
-- DeleteVehicle requires a typed binding for reference arguments.
```

See also: DeleteEntity
