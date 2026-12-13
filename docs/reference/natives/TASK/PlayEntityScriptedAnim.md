---
name: PlayEntityScriptedAnim
kind: native
category: TASK
status: experimental
confidence: guess
---

# PlayEntityScriptedAnim

Plays a scripted animation on the entity using a prepared animation descriptor.

```lua
PlayEntityScriptedAnim(entity: Entity, animationData: record reference): void
```

## Parameters

- `entity` (Entity): World entity affected by the operation.
- `animationData` (record reference): Prepared data for this action, passed by reference. Its field layout is incomplete.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The descriptor must remain valid for the call. It carries animation options and references.

## Example

```lua
-- PlayEntityScriptedAnim requires a typed binding for reference arguments.
```
