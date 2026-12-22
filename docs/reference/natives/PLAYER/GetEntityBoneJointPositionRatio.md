---
name: GetEntityBoneJointPositionRatio
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetEntityBoneJointPositionRatio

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
