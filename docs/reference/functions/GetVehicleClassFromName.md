---
name: GetVehicleClassFromName
kind: function
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleClassFromName

Gives the class of a vehicle.

```lua
GetVehicleClassFromName(model: Hash): integer
```

## Parameters

- `model` (Hash): Model name or hash.

## Returns

A class of the previous game: 1 for every car, 8 motorcycle, 9 quad, 10 and 11 work vehicles, 12 van, 13 bicycle, 14 boat, 15 helicopter, 16 plane, 17 bus, 18 ambulance, 19 military, 20 truck, 21 train.

## Notes

Client only. The game does not sort its cars like the previous game: sports cars and sedans are all 1. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
if GetVehicleClassFromName(model) == 8 then print("a motorcycle") end
```

See also: GetVehicleClass, GetModelCatalog
