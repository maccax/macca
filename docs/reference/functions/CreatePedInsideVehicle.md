---
name: CreatePedInsideVehicle
kind: function
category: PED
status: stable
confidence: verified
---

# CreatePedInsideVehicle

Creates a ped in a seat of a vehicle.

```lua
CreatePedInsideVehicle(vehicle: Vehicle, pedType: integer, model: Hash, seat: integer): Ped
```

## Parameters

- `vehicle` (Vehicle): The vehicle.
- `pedType` (integer): Read and ignored: it comes from the model.
- `model` (Hash): Model name or hash.
- `seat` (integer): -1 the driver, 0 the front passenger, then the back.

## Returns

The ped, or 0 when the seat is taken.

## Notes

Client only. In a thread: it waits for the ped. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
CreateThread(function()
    local driver = CreatePedInsideVehicle(vehicle, 4, 'cs_noah', -1)
end)
```

See also: CreatePed, TaskWarpPedIntoVehicle
