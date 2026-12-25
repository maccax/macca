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

Client only. Seen in game on 24 and 25/12/2026, driving included: 43 loads out of 60 came complete, up to 68 things in an ambulance, 0.1 to 0.6 seconds after the call. For the player of this PC only: send an event to the others. Two loads can be in the same vehicle, but a second one for the same bed added nothing. A load does not go in every vehicle, and the game says nothing when it refuses: 9 pairs out of 22 of its own lists put nothing (0x206DBA8C goes in a biff, not in an mb210). Try your pair, and count the things before and after: a vehicle can be born with up to eleven of its own.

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

See also: RequestPropSet2, DeletePropSet, GetVehiclePropSet
