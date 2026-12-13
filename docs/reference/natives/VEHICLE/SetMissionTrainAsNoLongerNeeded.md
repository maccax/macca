---
name: SetMissionTrainAsNoLongerNeeded
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# SetMissionTrainAsNoLongerNeeded

Releases the mission train from script ownership.

```lua
SetMissionTrainAsNoLongerNeeded(trainRef: inout<Vehicle>): void
```

## Parameters

- `trainRef` (inout<Vehicle>): Writable script reference to the mission train.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The caller’s writable train reference is cleared. The second value displayed in one usage is ignored.

## Example

```lua
-- SetMissionTrainAsNoLongerNeeded requires a typed binding for reference arguments.
```
