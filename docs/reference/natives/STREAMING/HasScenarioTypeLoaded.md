---
name: HasScenarioTypeLoaded
kind: native
category: STREAMING
status: stable
confidence: strong
---

# HasScenarioTypeLoaded

Checks whether the requested scenario type is loaded.

```lua
HasScenarioTypeLoaded(scenarioHash: Hash): boolean
```

## Parameters

- `scenarioHash` (Hash): Name key of a scenario streaming asset.

## Returns

True if the requested scenario type is loaded, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(HasScenarioTypeLoaded('DPS_Lean_Wall_OnLeft'))
```
