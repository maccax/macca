---
name: GetParkingSpots
kind: function
category: MAP
status: stable
confidence: verified
---

# GetParkingSpots

Gives the places where the game parks its vehicles around a point, 35,432 on the whole map: where a car comes out of a garage, a full car park, a car waiting in the street.

```lua
GetParkingSpots(coords: vector3, radius?: number): ParkingSpot[]
```

## Parameters

- `coords` (vector3): The point to search around.
- `radius` (number): How far from it, in metres: 50 without it, 1000 at most.

## Returns

Array starting at 1, the closest first. Each entry has coords (vector3, on the ground) and heading (in degrees), to give to CreateVehicle. Empty when there is none.

## Notes

Client and server. The places come from the data of the game, to within ten centimetres and one degree. A place can be taken by the traffic of the game: look before you use it.

## Example

```lua
-- client: a car on the closest free place
CreateThread(function()
    for _, spot in ipairs(GetParkingSpots(GetEntityCoords(PlayerPedId()), 100.0)) do
        if not IsPositionOccupied(spot.coords, 2.5, false, true, true, false, false, 0, false) then
            CreateVehicle('akane', spot.coords, spot.heading, true)
            return
        end
    end
end)
```

See also: CreateVehicle, GetPlaceCatalog, IsPositionOccupied
