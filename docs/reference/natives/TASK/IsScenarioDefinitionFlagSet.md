---
name: IsScenarioDefinitionFlagSet
kind: native
category: TASK
status: stable
confidence: strong
---

# IsScenarioDefinitionFlagSet

Tests a flag on the definition associated with a scenario point. Returns false if the definition is missing.

```lua
IsScenarioDefinitionFlagSet(definitionId: int64, flagIndex: integer): boolean
```

## Parameters

- `definitionId` (int64): Part of the scenario point reference used to resolve its definition.
- `flagIndex` (integer): Flag index in the definition, such as 11 or 130.

## Returns

Boolean result of the operation.

## Notes

Client only. The binding supplies reserved slots automatically. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScenarioDefinitionFlagSet(0, 0))
```
