---
name: DeleteMissionTrain
kind: native
category: VEHICLE
status: experimental
confidence: verified
---

# DeleteMissionTrain

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
