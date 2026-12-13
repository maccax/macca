---
name: GetVehicleInventoryId
kind: native
category: INVENTORY
status: experimental
confidence: strong
---

# GetVehicleInventoryId

Returns the vehicle inventory identifier, or -1 when the vehicle has no resolved inventory.

```lua
GetVehicleInventoryId(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Handle of the target vehicle.

## Returns

Signed 32-bit integer. Returns the vehicle inventory identifier, or -1 when the vehicle has no resolved inventory.

## Notes

Experimental client call.

See also: DoesInventoryExist
