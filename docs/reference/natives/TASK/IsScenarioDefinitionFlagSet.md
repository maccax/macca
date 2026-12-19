---
name: IsScenarioDefinitionFlagSet
kind: native
category: TASK
status: experimental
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

Experimental client call. The binding supplies reserved slots automatically.
