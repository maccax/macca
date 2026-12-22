---
name: CreateObject
kind: function
category: OBJECT
status: stable
confidence: verified
---

# CreateObject

Creates an object.

```lua
CreateObject(model: Hash, x: number, y: number, z: number): Object
```

## Parameters

- `model` (Hash): An object model of the game, its name or hash.
- `x` (number): X world coordinate. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate of its pivot.

## Returns

The object, or 0 on failure (the reason in the F8 console).

## Notes

Client and server. On the client, in a thread (CreateThread): it loads the model (5 s at most) and waits for the object; the network and mission flags of the previous game are read and do nothing: the object only exists for this player. The pivot goes where you say; PlaceObjectOnGroundProperly puts it on the ground. On the server: returns at once an object that every player sees when they come near (150 m), fixed in place, its collision kept; SetEntityCoords, SetEntityHeading, SetEntityRotation, SetEntityVisible and SetEntityAlpha change it for all, DeleteEntity removes it, and a resource that stops takes its objects with it. Seen in game on 22/12/2026. 10,000 at most on a server; a player sees the 400 nearest.

## Example

```lua
CreateThread(function()
    local object = CreateObject('prop_am_cup_paper_01a', GetEntityCoords(PlayerPedId()) + vector3(1.0, 0.0, 0.0))
    PlaceObjectOnGroundProperly(object, false, false)
    FreezeEntityPosition(object, true)
    Wait(10000)
    DeleteEntity(object)
end)
```

See also: CreateObjectNoOffset, DeleteEntity, PlaceObjectOnGroundProperly, AttachEntityToEntity, SetEntityHeading
