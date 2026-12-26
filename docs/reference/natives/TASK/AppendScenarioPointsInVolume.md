---
name: AppendScenarioPointsInVolume
kind: native
category: TASK
status: experimental
confidence: strong
---

# AppendScenarioPointsInVolume

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Appends scenario points in a volume to a managed list with optional type filtering and sorting.

```lua
AppendScenarioPointsInVolume(volumeId: integer, pointList: int64, scenarioType: Hash, applyFilter: boolean, sortPoints: boolean): int64
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `pointList` (int64): Managed scenario point list reference. New entries are appended.
- `scenarioType` (Hash): Scenario type hash to match. Zero allows a search without a type restriction.
- `applyFilter` (boolean): Enables an additional candidate filter. Its exact criteria are not confirmed yet.
- `sortPoints` (boolean): Sorts new points by descending X, then Y, then Z.

## Returns

Appends scenario points in a volume to a managed list with optional type filtering and sorting.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
AppendScenarioPointsInVolume(volumeId, pointList, scenarioType, applyFilter, sortPoints)
```
