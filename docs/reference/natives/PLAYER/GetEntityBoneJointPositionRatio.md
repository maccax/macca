---
name: GetEntityBoneJointPositionRatio
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetEntityBoneJointPositionRatio

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Measures an entity joint's relative position between its limits. Failure can also return zero.

```lua
GetEntityBoneJointPositionRatio(entity: Entity, partIndex: integer): number
```

## Parameters

- `entity` (Entity): Live entity handle.
- `partIndex` (integer): Articulated bone index for the current model, starting at 1 and below the bone count.

## Returns

Measures an entity joint's relative position between its limits. Failure can also return zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetEntityBoneJointPositionRatio(entity, partIndex)
```
