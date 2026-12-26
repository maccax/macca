---
name: SetPedIntoVehicle
kind: native
category: PED
status: stable
confidence: verified
---

# SetPedIntoVehicle

Places a ped into a vehicle seat at once, without the getting-in animation.

```lua
SetPedIntoVehicle(ped: Ped, vehicle: Vehicle, seatIndex: integer): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `vehicle` (Vehicle): Vehicle being tested or entered. Use a current vehicle handle.
- `seatIndex` (integer): -1 selects the driver. Passenger slots start at 0. -2 also occurs, but its selection rule is not known yet. Seen in the game: 0, 1, 2, 3, -1, -2.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. Check that the seat is free first (GetPedInVehicleSeat): an occupied seat may be refused. The new seat of the player's character reaches the server and the other players whatever moved it; the server refuses a seat another player holds and gives the player their own seat back. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
-- Moves the player to the front passenger seat of their vehicle, if it is free.
local ped = PlayerPedId()
local vehicle = GetVehiclePedIsUsing(ped)
if vehicle ~= 0 and GetPedInVehicleSeat(vehicle, 0) == 0 then
    SetPedIntoVehicle(ped, vehicle, 0)
end
```

See also: GetPedInVehicleSeat, GetVehicleMaxNumberOfPassengers, GetVehiclePedIsUsing, IsPedSittingInAnyVehicle
