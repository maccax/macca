---
name: GetEntityBoneJointType
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetEntityBoneJointType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns a bone joint type. Zero means rotation, two means translation and 255 means the lookup failed.

```lua
GetEntityBoneJointType(entity: Entity, partIndex: integer): uint32
```

## Parameters

- `entity` (Entity): Live entity handle.
- `partIndex` (integer): Articulated bone index for the current model, starting at 1 and below the bone count.

## Returns

Returns a bone joint type. Zero means rotation, two means translation and 255 means the lookup failed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityBoneJointType(entity, partIndex)
```
