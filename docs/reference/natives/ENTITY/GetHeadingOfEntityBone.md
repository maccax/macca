---
name: GetHeadingOfEntityBone
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetHeadingOfEntityBone

Returns the bone's orientation as three Euler angles in the selected order.

```lua
GetHeadingOfEntityBone(entity: Entity, boneIndex: integer, alternatePose: boolean, rotationOrder: integer): vector3
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `boneIndex` (integer): Zero-based index in this skeleton. Obtain it for the same model and reject a negative lookup result.
- `alternatePose` (boolean): True first tries an alternate animated pose for the bone, with a skeleton fallback. Seen in the game: 0.
- `rotationOrder` (integer): Euler rotation order, 0-5. Use the order used to produce the angles. Order 2 occurs with entity rotations. Seen in the game: 2.

## Returns

The bone's orientation as three Euler angles in the selected order.

## Notes

Client only. The result contains angles in degrees. The supplied order determines their interpretation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
local me = PlayerPedId()
local bone = GetEntityBoneIndexByName(me, 'SKEL_Head')
if bone >= 0 then print(GetHeadingOfEntityBone(me, bone, false, 2)) end
```

See also: GetEntityBoneIndexByName, GetWorldPositionOfEntityBone
