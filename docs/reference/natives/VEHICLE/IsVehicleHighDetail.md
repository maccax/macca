---
name: IsVehicleHighDetail
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleHighDetail

Tells whether the detailed model of the vehicle is loaded, not whether it is shown.

```lua
IsVehicleHighDetail(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle, just created or just dressed.

## Returns

True once the detailed model of the vehicle is loaded.

## Notes

Client only. True 0.16 to 0.62 s after a creation, sometimes false again for a moment. The car is then still drawn as its far model, half transparent, until GetEntityAlpha gives 255, about one second after its creation (fourteen cars filmed in game on 25/12/2026): wait for that one before you show it. Neither tells that the paint is there: a two-tone vehicle kept one colour grey for close to 2 s, the first time its model was shown.

## Example

```lua
-- Behind your own screen, until the car can be shown
local function ready(car)
    local limit = GetGameTimer() + 4000
    while GetGameTimer() < limit do
        if GetEntityAlpha(car) == 255 and HaveVehicleModsStreamedIn(car) then return true end
        Wait(0)
    end
    return false
end
```

See also: GetEntityAlpha, HaveVehicleModsStreamedIn, RequestVehicleHighDetailModel, CreateVehicle
