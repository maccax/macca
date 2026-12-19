---
name: IsScenarioBlockingAreaValid
kind: native
category: PED
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScenarioBlockingAreaValid(0))
```

See also: AddScenarioBlockingVolume, RemoveScenarioBlockingArea
