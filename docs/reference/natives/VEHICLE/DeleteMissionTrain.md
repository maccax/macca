---
name: DeleteMissionTrain
kind: native
category: VEHICLE
status: experimental
confidence: guess
---

# DeleteMissionTrain

Deletes a mission train through its reference.

```lua
DeleteMissionTrain(trainRef: inout<Vehicle>): void
```

## Parameters

- `trainRef` (inout<Vehicle>): Writable script reference to the mission train.

## Returns

No return value.

## Notes

Client only. No Lua binding for this reference layout. The train reference is passed by address and cleared on return.

## Example

```lua
-- DeleteMissionTrain requires a typed binding for reference arguments.
```
