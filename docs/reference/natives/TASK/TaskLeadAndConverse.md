---
name: TaskLeadAndConverse
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskLeadAndConverse

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Asks the ped to lead the way while talking.

```lua
TaskLeadAndConverse(leader: Entity, targetPed: Ped, movementData: bytes[128], enabled: boolean, firstValue: number, secondValue: number, thirdValue: number, fourthValue: number, fifthValue: number): void
```

## Parameters

- `leader` (Entity): Ped leading the movement.
- `targetPed` (Ped): Other ped taking part in the conversation.
- `movementData` (bytes[128]): 128-byte structure containing an entity reference. Its layout is only partially known.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `firstValue` (number): Single-precision value. Units and limits are not known yet.
- `secondValue` (number): Single-precision value. Units and limits are not known yet.
- `thirdValue` (number): Single-precision value. Units and limits are not known yet.
- `fourthValue` (number): Single-precision value. Units and limits are not known yet.
- `fifthValue` (number): Single-precision value. Units and limits are not known yet.

## Returns

No return value.

See also: GetIsWaypointRecordingLoaded, GetScriptTaskStatus, TaskFollowNavMeshToCoord
