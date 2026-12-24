---
name: GetEntityBoneIndexByHash
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityBoneIndexByHash

Returns the bone index in the queried skeleton, or -1 for a zero or unknown key.

```lua
GetEntityBoneIndexByHash(entity: Entity, boneKey: Hash): integer
```

## Parameters

- `entity` (Entity): Live entity handle.
- `boneKey` (Hash): Nonzero key of the bone to look up in the skeleton.

## Returns

Returns the bone index in the queried skeleton, or -1 for a zero or unknown key.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityBoneIndexByHash(PlayerPedId(), GetHashKey('PH_R_Hand')))
```
