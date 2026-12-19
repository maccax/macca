---
name: GetEntityBoneOffset
kind: native
category: ENTITY
status: experimental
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

The logical result type is unresolved.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.
