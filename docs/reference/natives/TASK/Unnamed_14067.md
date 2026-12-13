---
name: Unnamed_14067
kind: native
category: TASK
status: experimental
confidence: guess
---

# Unnamed_14067

Constructs a ped task from a target, packed descriptors and motion parameters and queues it as task type 116.

```lua
Unnamed_14067(owner: bytes[16], ped: Ped, motionA: bytes[32], motionB: bytes[32], motionC: bytes[32], motionD: bytes[32], enabled: boolean, firstValue: number, secondValue: number, thirdValue: number, fourthValue: number, fifthValue: number): void
```

## Parameters

- `owner` (bytes[16]): Inline payload with unresolved fields.
- `ped` (Ped): Current ped handle.
- `motionA` (bytes[32]): Inline payload with unresolved fields.
- `motionB` (bytes[32]): Inline payload with unresolved fields.
- `motionC` (bytes[32]): Inline payload with unresolved fields.
- `motionD` (bytes[32]): Inline payload with unresolved fields.
- `enabled` (boolean): True requests the enabled state and false the disabled state.
- `firstValue` (number): Single-precision value. Units and limits are unresolved.
- `secondValue` (number): Single-precision value. Units and limits are unresolved.
- `thirdValue` (number): Single-precision value. Units and limits are unresolved.
- `fourthValue` (number): Single-precision value. Units and limits are unresolved.
- `fifthValue` (number): Single-precision value. Units and limits are unresolved.

## Returns

No return value.

See also: GetIsWaypointRecordingLoaded, GetScriptTaskStatus, TaskFollowNavMeshToCoord

Nobody knows its real name yet: `Unnamed_14067` is a placeholder. An idea? Open an issue.
