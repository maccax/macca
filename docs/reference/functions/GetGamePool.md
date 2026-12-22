---
name: GetGamePool
kind: function
category: ENTITY
status: stable
confidence: strong
---

# GetGamePool

Returns every ped or every vehicle the game has loaded around the player, whoever made them: the game, a resource or another player.

```lua
GetGamePool(name: string): table
```

## Parameters

- `name` (string): 'CPed' for the peds (the player too), 'CVehicle' for the vehicles.

## Returns

A list of entities, in no particular order.

## Notes

Client and server. The list is made anew at each call: ask once in a while, not on every frame. On the client, objects ('CObject') are not given this way, there are thousands of them: GetEntitiesNearPoint finds those around a place, GetClosestObjectOfType the nearest of a model. On the server, the lists hold what the players share, and CObject the objects of the server.

## Example

```lua
local me = GetEntityCoords(PlayerPedId())
for _, ped in ipairs(GetGamePool('CPed')) do
    if ped ~= PlayerPedId() and #(GetEntityCoords(ped) - me) < 10.0 then print(ped, GetEntityModel(ped)) end
end
```

See also: GetEntityCoords, GetEntityModel, DoesEntityExist, GetClosestVehicle, GetEntitiesNearPoint, GetClosestObjectOfType
