---
name: RemoveScenarioBlockingArea
kind: native
category: PED
status: stable
confidence: strong
---

# RemoveScenarioBlockingArea

Removes the specified scenario blocking area.

```lua
RemoveScenarioBlockingArea(areaId: integer): void
```

## Parameters

- `areaId` (integer): Scenario blocking-area identifier from a successful creation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
RemoveScenarioBlockingArea(0)
```

See also: AddScenarioBlockingVolume, IsScenarioBlockingAreaValid
