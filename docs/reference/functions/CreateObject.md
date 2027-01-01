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
CreateObject(model: Hash, x: number, y: number, z: number, isNetwork: boolean = false): Object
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

Client and server. The pivot goes exactly where you say; for an object made by a server script, since Macca 0.7.3 (before, the bottom of its model went there). On the client, in a thread (CreateThread): it loads the model (5 s at most) and waits for the object. With isNetwork, the game of the player who creates it holds the real one: where your script moves it, turns it, hides it, or what it attaches it to (a player, a vehicle, another object), is shown to the others. They see it slide when it moves, not fall or roll on its own physics between two readings (10 a second); a player tells 4 changes per reading at most. NetworkRequestControlOfEntity gives it to another player. It counts in the 50 entities of the player (sync_maxScriptEntities) and leaves with the resource. The pivot goes where you say; PlaceObjectOnGroundProperly puts it on the ground. On the server: returns at once an object that every player sees when they come near (150 m), fixed in place, its collision kept; SetEntityCoords, SetEntityHeading, SetEntityRotation, SetEntityVisible and SetEntityAlpha change it for all, DeleteEntity removes it, and a resource that stops takes its objects with it. Seen in game on 22/12/2026. 10,000 at most on a server; a player sees the 400 nearest. About 450 small models show nothing when created alone, though DoesEntityHaveDrawable and IsEntityVisible say yes: grass, leaves, seaweed and shells the ground sows (veg_grass..., veg_weed...), mirrors (mint_mirror...), swarms (vfx_ip...), markers for scripts (prop_am_code_ib...). Some 2,300 have one face only, a poster, a screen: nothing from behind (31/12/2026).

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
