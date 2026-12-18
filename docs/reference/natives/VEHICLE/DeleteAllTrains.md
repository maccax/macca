---
name: DeleteAllTrains
kind: native
category: VEHICLE
status: stable
confidence: probable
---

# DeleteAllTrains

Removes trains eligible for deletion under the game's exclusion rules.

```lua
DeleteAllTrains(): void
```

## Returns

No return value.

## Notes

Client only.

## Example

```lua
local function clearEligibleTrains()
    DeleteAllTrains()
end
```

See also: AddTrainPopulationRule, CreateMissionTrain
