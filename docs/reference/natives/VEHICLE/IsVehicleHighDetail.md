---
name: IsVehicleHighDetail
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# IsVehicleHighDetail

Tells whether the detailed model of the vehicle is on the screen.

```lua
IsVehicleHighDetail(vehicle: Vehicle): boolean
```

## Parameters

- `vehicle` (Vehicle): The vehicle, just created or just dressed.

## Returns

Tells whether the detailed model of the vehicle is on the screen.

## Notes

Client only. Checked in game on 25/12/2026: true 0.26 to 0.62 s after the creation, on three models. It is sometimes true for one frame, then false, then true for good: wait for two true answers in a row. It does not tell that the paint is there: a two-tone vehicle kept one colour grey for close to 2 s, the first time its model was shown.

## Example

```lua
-- Behind your own screen, until the car can be shown
local function ready(car)
    local seen, limit = 0, GetGameTimer() + 4000
    while seen < 2 and GetGameTimer() < limit do
        seen = IsVehicleHighDetail(car) and HaveVehicleModsStreamedIn(car) and seen + 1 or 0
        Wait(200)
    end
    return seen == 2
end
```

See also: HaveVehicleModsStreamedIn, RequestVehicleHighDetailModel, CreateVehicle
