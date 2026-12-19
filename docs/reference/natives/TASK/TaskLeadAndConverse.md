---
name: TaskLeadAndConverse
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskLeadAndConverse

Asks the ped to lead the way while talking.

```lua
TaskLeadAndConverse(leader: Entity, targetPed: Ped, movementData: bytes[128], enabled: boolean, firstValue: number, secondValue: number, thirdValue: number, fourthValue: number, fifthValue: number): void
```

## Parameters

- `leader` (Entity): Ped leading the movement.
- `targetPed` (Ped): Other ped taking part in the conversation.
- `movementData` (bytes[128]): 128-byte structure containing an entity reference. Its layout is only partially known.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `firstValue` (number): Single-precision value. Units and limits are unresolved.
- `secondValue` (number): Single-precision value. Units and limits are unresolved.
- `thirdValue` (number): Single-precision value. Units and limits are unresolved.
- `fourthValue` (number): Single-precision value. Units and limits are unresolved.
- `fifthValue` (number): Single-precision value. Units and limits are unresolved.

## Returns

No return value.

See also: GetIsWaypointRecordingLoaded, GetScriptTaskStatus, TaskFollowNavMeshToCoord
