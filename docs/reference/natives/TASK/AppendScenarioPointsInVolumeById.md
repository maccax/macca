---
name: AppendScenarioPointsInVolumeById
kind: native
category: TASK
status: stable
confidence: strong
---

# AppendScenarioPointsInVolumeById

Lists the scenario points inside the volume with this ID. Can filter and sort them.

```lua
AppendScenarioPointsInVolumeById(volumeId: integer, pointList: integer, scenarioType: Hash, applyFilter: boolean, sortPoints: boolean): table
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `pointList` (integer): 0. The game makes the list itself: you receive it.
- `scenarioType` (Hash): Scenario type hash to match. Zero allows a search without a type restriction.
- `applyFilter` (boolean): Enables an additional candidate filter. Its exact criteria are not confirmed yet.
- `sortPoints` (boolean): Sorts new points by descending X, then Y, then Z.

## Returns

- `list` (table): The list: numbers, or one table per entry when an entry holds several. Empty when the game has none.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
for _, point in ipairs(AppendScenarioPointsInVolumeById(volume, 0, 0, false, true)) do print(point) end
```
