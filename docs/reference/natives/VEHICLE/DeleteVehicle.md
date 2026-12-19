---
name: DeleteVehicle
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# DeleteVehicle

Requests vehicle removal and clears the supplied reference.

```lua
DeleteVehicle(vehicleRef: Vehicle): void
```

## Parameters

- `vehicleRef` (Vehicle): 16-byte vehicle reference. Deletion clears it.

## Returns

No return value.

## Notes

Client only. Deletion clears both words of that reference. Checked in game on 19/12/2026: the car is gone.

## Example

```lua
DeleteVehicle(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: DeleteEntity
