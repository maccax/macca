---
name: IsScenarioBlockingAreaValid
kind: native
category: PED
status: experimental
confidence: strong
---

# IsScenarioBlockingAreaValid

Checks whether the scenario blocking area is valid.

```lua
IsScenarioBlockingAreaValid(areaId: integer): boolean
```

## Parameters

- `areaId` (integer): Scenario blocking-area identifier from a successful creation.

## Returns

true if the scenario blocking area is valid, otherwise false.

## Notes

Client only.

See also: AddScenarioBlockingVolume, RemoveScenarioBlockingArea
