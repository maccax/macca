---
name: CreateMissionTrain
kind: native
category: VEHICLE
status: requires-vm-setting
confidence: verified
---

# CreateMissionTrain

Requests the creation of a mission train.

```lua
CreateMissionTrain(requestData: bytes[48], context: int64, taskRole: uint32): int64
```

## Parameters

- `requestData` (bytes[48]): 48-byte train creation request. The complete public layout is unknown.
- `context` (int64): Task-owner context value. Accepted values depend on the request.
- `taskRole` (uint32): Train request role selector. The supported codes remain unknown.

## Returns

The train creation request ID.

## Notes

Client only. Requires the game script VM setting and an active script VM. The result identifies a request. The descriptor layout and ownership requirements remain partly unknown.

## Example

```lua
local function query(requestData, context, taskRole)
    return CreateMissionTrain(requestData, context, taskRole)
end
```

See also: DeleteAllEligibleTrains, CanSpawnTrainConsist
