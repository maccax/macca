---
name: GetPetrolCapacityAndLevel
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetPetrolCapacityAndLevel

Writes the tank capacity and current fuel quantity to two separate outputs. Their ratio is the fill fraction.

```lua
GetPetrolCapacityAndLevel(vehicle: Vehicle): (number, number)
```

## Parameters

- `vehicle` (Vehicle): Live vehicle whose component or surface the operation accesses.

## Returns

- `capacityOut` (number): Tank capacity.
- `levelOut` (number): Remaining fuel amount.

## Notes

Client only. Checked in game on 19/12/2026: a tank of 50 with 37.5 in it.

## Example

```lua
local capacityOut, levelOut = GetPetrolCapacityAndLevel(GetVehiclePedIsUsing(PlayerPedId()))
print(capacityOut, levelOut)
```

See also: SetPetrolLevelFraction
