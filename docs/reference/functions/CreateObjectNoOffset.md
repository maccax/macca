---
name: CreateObjectNoOffset
kind: function
category: OBJECT
status: stable
confidence: verified
---

# CreateObjectNoOffset

Creates an object.

```lua
CreateObjectNoOffset(model: Hash, x: number, y: number, z: number): Object
```

## Parameters

- `model` (Hash): An object model of the game, its name or hash.
- `x` (number): X world coordinate. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate of its pivot.

## Returns

The object, or 0 on failure (the reason in the F8 console).

## Notes

Client only, in a thread (CreateThread): it loads the model (5 s at most) and waits for the object. The network and mission flags of the previous game are read and do nothing: the object only exists for this player. The pivot goes where you say; PlaceObjectOnGroundProperly puts it on the ground. The two functions do the same.

## Example

```lua
CreateThread(function()
    local object = CreateObject('prop_am_cup_paper_01a', GetEntityCoords(PlayerPedId()) + vector3(1.0, 0.0, 0.0))
    PlaceObjectOnGroundProperly(object, false, false)
    FreezeEntityPosition(object, true)
    Wait(10000)
    DeleteObject(object)
end)
```

See also: CreateObject, DeleteObject, PlaceObjectOnGroundProperly, AttachEntityToEntity, SetEntityHeading
