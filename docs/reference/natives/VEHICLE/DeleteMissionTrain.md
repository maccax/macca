---
name: DeleteMissionTrain
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# DeleteMissionTrain

Deletes a mission train through its reference.

```lua
DeleteMissionTrain(trainRef: Entity): void
```

## Parameters

- `trainRef` (Entity): Script reference to the mission train.

## Returns

No return value.

## Notes

Client only. The train reference is passed by address and cleared on return.
