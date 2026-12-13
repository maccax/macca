---
name: DeleteAllEligibleTrains
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# DeleteAllEligibleTrains

Removes trains eligible for deletion under the game's exclusion rules.

```lua
DeleteAllEligibleTrains(): void
```

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function clearEligibleTrains()
    DeleteAllEligibleTrains()
end
```

See also: AddTrainPopulationRule, CreateMissionTrain
