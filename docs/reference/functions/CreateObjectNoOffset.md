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
CreateObjectNoOffset(model: Hash, x: number, y: number, z: number, isNetwork: boolean = false): Object
```

## Parameters

- `model` (Hash): An object model of the game, its name or hash.
- `x` (number): X world coordinate. A vector3 can replace x, y and z.
- `y` (number): Y world coordinate.
- `z` (number): Z world coordinate of its pivot.
- `isNetwork` (boolean): On the client. true: every player sees it, and the function waits for the server's answer, a few images. false: it exists for this player only.

## Returns

The object, or 0 on failure (the reason in the F8 console).

## Notes

Client and server. It is CreateObject under another name, kept for converted scripts: the pivot always goes where you say. See CreateObject.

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

See also: CreateObject, DeleteEntity, PlaceObjectOnGroundProperly, AttachEntityToEntity, SetEntityHeading
