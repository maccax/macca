---
name: SetVehicleNumberPlateText
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleNumberPlateText

Writes the plate of a vehicle.

```lua
SetVehicleNumberPlateText(vehicle: Vehicle, text: string): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `text` (string): 8 letters, digits or spaces at most; lower case becomes upper case, and a short text is centred.

## Returns

false when the text does not fit, or when the vehicle is not complete yet.

## Notes

Client and server. Every player sees it when the server writes it, or when your game simulates the vehicle. A personalised plate of the game hides it. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local vehicle = GetVehiclePedIsIn(PlayerPedId())
SetVehicleNumberPlateText(vehicle, 'MACCA 1')
print(GetVehicleNumberPlateText(vehicle))
```

See also: GetVehicleNumberPlateText, RandomizeVehicleNumberPlateText
