---
name: SetVehicleLights
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# SetVehicleLights

Selects automatic, forced-off or forced-on headlights.

```lua
SetVehicleLights(vehicle: Vehicle, lightMode: integer): void
```

## Parameters

- `vehicle` (Vehicle): Vehicle to inspect or modify. Use an existing vehicle handle.
- `lightMode` (integer): 0 lets the game decide, 1 forces off, 2 forces on.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetVehicleLights(car, 2) end
```

See also: SetVehicleFullbeam, SetVehicleHasUnbreakableLights
