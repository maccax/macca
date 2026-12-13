---
name: DisableAmbientRoadPopulation
kind: native
category: POPULATION
status: experimental
confidence: probable
---

# DisableAmbientRoadPopulation

Registers a road population suppression request for the calling game script.

```lua
DisableAmbientRoadPopulation(immediate: boolean, secondRoadOption: boolean): void
```

## Parameters

- `immediate` (boolean): True also triggers an immediate road population update.
- `secondRoadOption` (boolean): Second switch stored with the calling script’s suppression request. Its population category is unconfirmed.

## Returns

No return value.

See also: EnableAmbientRoadPopulation
