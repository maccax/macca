---
name: GetEntityBoneOffset
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityBoneOffset

Returns the apparent bone offset in entity space. An invalid index gives a zero vector.

```lua
GetEntityBoneOffset(entity: Entity, boneIndex: integer): vector3
```

## Parameters

- `entity` (Entity): World entity reference.
- `boneIndex` (integer): Zero-based index into the skeleton. It must be below the bone count.

## Returns

The real type of this result is not known yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityBoneOffset(PlayerPedId(), 0))
```
