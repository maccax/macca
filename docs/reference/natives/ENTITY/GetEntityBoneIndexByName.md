---
name: GetEntityBoneIndexByName
kind: native
category: ENTITY
status: stable
confidence: verified
---

# GetEntityBoneIndexByName

Finds a bone of an entity by its name.

```lua
GetEntityBoneIndexByName(entity: Entity, bone: Hash): integer
```

## Parameters

- `entity` (Entity): The entity.
- `bone` (Hash): Name of the bone, or its hash.

## Returns

Index of the bone, -1 when the entity does not have it.

## Notes

Client only. Seen in game on 19/12/2026 in races. Measured on 24/12/2026: a bone of a person has another number from one model to the next, so always go through its name; those of a vehicle keep theirs.

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
local bone = GetEntityBoneIndexByName(car, 'bonnet')
if bone >= 0 then print(GetWorldPositionOfEntityBone(car, bone)) end
```

See also: GetWorldPositionOfEntityBone
