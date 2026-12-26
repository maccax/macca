---
name: AttachEntityToEntity
kind: native
category: ENTITY
status: stable
confidence: strong
---

# AttachEntityToEntity

Attaches a child entity to a parent at a bone-relative offset and orientation.

```lua
AttachEntityToEntity(child: Entity, parent: Entity, boneIndex: integer, offset: vector3, rotation: vector3, attachmentOption: boolean = false, softPin: boolean = false, collisionEnabled: boolean = false, attachmentMode: boolean = false, rotationOrder: integer = 2): void
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.
- `parent` (Entity): Handle of the entity that carries the child.
- `boneIndex` (integer): Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result. Seen in the game: 0.
- `offset` (vector3): Displacement from the reference origin along its axes, in metres.
- `rotation` (vector3): Euler angles around the three axes, in degrees.
- `attachmentOption` (boolean): Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
- `softPin` (boolean): Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
- `collisionEnabled` (boolean): True enables collision handling. False disables it. Seen in the game: 0.
- `attachmentMode` (boolean): Attachment switch. Behaviour when changed in isolation is not confirmed yet. Seen in the game: 0.
- `rotationOrder` (integer): Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
-- a cup in the right hand of the player
CreateThread(function()
    local me = PlayerPedId()
    local cup = CreateObject('prop_am_cup_paper_01a', GetEntityCoords(me))
    AttachEntityToEntity(cup, me, GetEntityBoneIndexByName(me, 'SKEL_R_Hand'), vector3(0.1, 0.0, 0.0), vector3(0.0, 0.0, 0.0))
end)
```

See also: SetEntityCollision, GetEntityBoneIndexByName, IsEntityAttached
