---
name: SetVehicleAsNoLongerNeeded
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetVehicleAsNoLongerNeeded

Releases the script's claim on a vehicle and can clear the supplied reference.

```lua
SetVehicleAsNoLongerNeeded(vehicleRef: Vehicle): void
```

## Parameters

- `vehicleRef` (Vehicle): Storage containing the current 16-byte reference. The operation can clear it.

## Returns

No return value.

## Notes

Client only. Checked in game on 19/12/2026: the car is given back to the game and stays where it is.

## Example

```lua
SetVehicleAsNoLongerNeeded(GetVehiclePedIsUsing(PlayerPedId()))
```

See also: IsEntityAMissionEntity, SetPedAsNoLongerNeeded, DoesThreadOwnThisEntity
