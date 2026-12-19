---
name: GetWorldPositionOfEntityBone
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetWorldPositionOfEntityBone

Returns the position of a bone of an entity.

```lua
GetWorldPositionOfEntityBone(entity: Entity, boneIndex: integer): vector3
```

## Parameters

- `entity` (Entity): The entity.
- `boneIndex` (integer): Index given by GetEntityBoneIndexByName.

## Returns

Where the bone is in the world; vector3(0, 0, 0) for a wrong index.

## Notes

Client only. Seen in game on 19/12/2026 in races.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local bone = GetEntityBoneIndexByName(car, 'bonnet')
if bone >= 0 then print(GetWorldPositionOfEntityBone(car, bone)) end
```

See also: GetEntityBoneIndexByName
