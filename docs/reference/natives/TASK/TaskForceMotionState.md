---
name: TaskForceMotionState
kind: native
category: TASK
status: experimental
confidence: probable
---

# TaskForceMotionState

Requests a motion state for the ped.

```lua
TaskForceMotionState(ped: Ped, stateHash: Hash, force: boolean): void
```

## Parameters

- `ped` (Ped): Character receiving the order or being queried. Use a live ped handle.
- `stateHash` (Hash): 32-bit identifier of the desired motion state.
- `force` (boolean): Forces the requested state. Accepts true or false.

## Returns

No return value.

## Notes

Client only.
