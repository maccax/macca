---
name: GetEntityBoneIndexByName
kind: native
category: ENTITY
status: experimental
confidence: verified
---

# GetEntityBoneIndexByName

Returns the skeleton index for the bone, or −1 if the lookup fails.

```lua
GetEntityBoneIndexByName(entity: Entity, boneKey: Hash): integer
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `boneKey` (Hash): 32-bit bone name identifier for the model’s skeleton.

## Returns

The skeleton index for the bone, or −1 if the lookup fails.

## Notes

Client only.

See also: GetWorldPositionOfEntityBone, GetHeadingOfEntityBone, GetEntityForwardVector
