---
name: DisableAmbientRoadPopulation
kind: native
category: POPULATION
status: stable
confidence: strong
---

# DisableAmbientRoadPopulation

Requests suspension of ambient road traffic for the caller.

```lua
DisableAmbientRoadPopulation(immediate: boolean, secondRoadOption: boolean = false): void
```

## Parameters

- `immediate` (boolean): True also triggers an immediate road population update.
- `secondRoadOption` (boolean): Additional switch stored with the request. The affected category is unknown.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
DisableAmbientRoadPopulation(true, true)
```

See also: EnableAmbientRoadPopulation
