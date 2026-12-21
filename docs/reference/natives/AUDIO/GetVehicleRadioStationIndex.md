---
name: GetVehicleRadioStationIndex
kind: native
category: AUDIO
status: stable
confidence: verified
---

# GetVehicleRadioStationIndex

Returns the vehicle's radio station index. Returns 255 for an inactive radio or an unlisted station and minus one on lookup failure.

```lua
GetVehicleRadioStationIndex(vehicle: Vehicle): integer
```

## Parameters

- `vehicle` (Vehicle): Existing vehicle.

## Returns

Returns the vehicle's radio station index. Returns 255 for an inactive radio or an unlisted station and minus one on lookup failure.

## Notes

Client only. Checked in game on 21/12/2026: the same number as GetPlayerRadioStationIndex for the player's car.

## Example

```lua
print(GetVehicleRadioStationIndex(GetVehiclePedIsUsing(PlayerPedId())))
```
