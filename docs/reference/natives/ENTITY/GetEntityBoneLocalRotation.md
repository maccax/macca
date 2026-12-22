---
name: GetEntityBoneLocalRotation
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityBoneLocalRotation

Returns the three bone angles in model space in the selected rotation order. An alternate pose can be requested.

```lua
GetEntityBoneLocalRotation(entity: Entity, boneIndex: integer, alternatePose: boolean, rotationOrder: integer): vector3
```

## Parameters

- `entity` (Entity): Live entity handle.
- `boneIndex` (integer): Valid index in this entity's skeleton.
- `alternatePose` (boolean): Requests another pose if available. Use false for the usual pose.
- `rotationOrder` (integer): Rotation order from 0 through 5.

## Returns

Returns the three bone angles in model space in the selected rotation order. An alternate pose can be requested.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(GetEntityBoneLocalRotation(PlayerPedId(), 0, true, 0))
```
