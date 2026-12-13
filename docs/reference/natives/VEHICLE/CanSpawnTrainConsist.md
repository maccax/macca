---
name: CanSpawnTrainConsist
kind: native
category: VEHICLE
status: stable
confidence: verified
---

# CanSpawnTrainConsist

Checks whether there is room to spawn this train consist.

```lua
CanSpawnTrainConsist(consistHash: Hash): boolean
```

## Parameters

- `consistHash` (Hash): Name or hash of a train consist definition.

## Returns

true if there is room to spawn this train consist, otherwise false.

## Notes

Client only.

## Example

```lua
local function query(consistHash)
    return CanSpawnTrainConsist(consistHash)
end
```

See also: CreateMissionTrain, SetRandomTrains
