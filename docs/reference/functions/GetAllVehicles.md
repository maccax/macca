---
name: GetAllVehicles
kind: function
category: ENTITY
status: stable
confidence: verified
---

# GetAllVehicles

Lists the vehicles: on the server, those of all the players and of the shared traffic; on the client, those in your game.

```lua
GetAllVehicles(): {Vehicle}
```

## Returns

The vehicles.

## Notes

Client and server. On the client, the same as GetGamePool('CVehicle'). The list is made anew at each call.

## Example

```lua
-- server: the cars nobody drives
for _, car in ipairs(GetAllVehicles()) do
    if GetPedInVehicleSeat(car, -1) == 0 then print(car, GetEntityCoords(car)) end
end
```

See also: GetAllPeds, GetGamePool, GetEntityModel
