---
name: RandomizeVehicleNumberPlateText
kind: native
category: VEHICLE
status: stable
confidence: strong
---

# RandomizeVehicleNumberPlateText

Gives a vehicle a new random plate, in the style of the game.

```lua
RandomizeVehicleNumberPlateText(vehicle: Vehicle): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle.

## Returns

No return value.

## Notes

Client only. A personalised plate is removed.

## Example

```lua
RandomizeVehicleNumberPlateText(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: GetVehicleNumberPlateText, SetVehicleNumberPlateText
