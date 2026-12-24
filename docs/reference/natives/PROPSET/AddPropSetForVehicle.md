---
name: AddPropSetForVehicle
kind: native
category: PROPSET
status: stable
confidence: verified
---

# AddPropSetForVehicle

Puts a load of the game in a vehicle: crates in the bed of a pickup, tools in a boot, a surfboard, a coffee on the dashboard. The things keep their place while it drives, and go with it.

```lua
AddPropSetForVehicle(vehicle: Vehicle, propSetKey: Hash): void
```

## Parameters

- `vehicle` (Vehicle): The vehicle to load.
- `propSetKey` (Hash): The load, by its hash: the game made each one for some models.

## Returns

No return value.

## Notes

Client only. Seen in game on 24/12/2026 with six loads on five models, driving included. For the player of this PC only: send an event to the others. Two loads can be in the same vehicle.

## Example

```lua
-- a load in the bed of a bison, the pickup
local function loaded(pickup)
    CreateThread(function()
        local load = 0xC0A4A113
        RequestPropSet2(load)
        while not HasPropSetLoaded2(load) do Wait(0) end
        AddPropSetForVehicle(pickup, load)
    end)
end
```

See also: DeletePropSet, GetVehiclePropSet
