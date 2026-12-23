---
name: GetVehicleEngineRpm
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# GetVehicleEngineRpm

Reads how fast a vehicle's engine turns.

```lua
GetVehicleEngineRpm(vehicle: Vehicle): number
```

## Parameters

- `vehicle` (Vehicle): Vehicle to read.

## Returns

The engine speed, in revolutions per minute; 0 with the engine off.

## Notes

Client only. Read at every frame in a race on 24/12/2026, on a Fathom FR36: 800 at idle, up to 6,913 in first gear, then 4,720 after the shift. Real revolutions per minute, not a number from 0 to 1.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId(), false)
if car ~= 0 then print(('%d rpm'):format(GetVehicleEngineRpm(car))) end
```

See also: GetEntitySpeed, SetVehicleEngineOn, GetIsVehicleEngineRunning
