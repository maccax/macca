---
name: AppendScenarioPointsInVolumeById
kind: native
category: TASK
status: experimental
confidence: strong
---

# AppendScenarioPointsInVolumeById

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends scenario points within the volume identified by ID. Can filter and sort the new points.

```lua
AppendScenarioPointsInVolumeById(volumeId: integer, pointList: int64, scenarioType: Hash, applyFilter: boolean, sortPoints: boolean): int64
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `pointList` (int64): Managed scenario point list reference. New entries are appended.
- `scenarioType` (Hash): Scenario type hash to match. Zero allows a search without a type restriction.
- `applyFilter` (boolean): Enables an additional candidate filter. Its exact criteria are not confirmed yet.
- `sortPoints` (boolean): Sorts new points by descending X, then Y, then Z.

## Returns

Appends scenario points within the volume identified by ID. Can filter and sort the new points.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendScenarioPointsInVolumeById(volumeId, pointList, scenarioType, applyFilter, sortPoints)
```
