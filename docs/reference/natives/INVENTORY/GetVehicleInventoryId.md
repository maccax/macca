---
name: GetVehicleInventoryId
kind: native
category: INVENTORY
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetVehicleInventoryId(GetVehiclePedIsUsing(PlayerPedId())))
```

See also: DoesInventoryExist
