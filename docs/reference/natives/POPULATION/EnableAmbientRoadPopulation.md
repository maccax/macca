---
name: EnableAmbientRoadPopulation
kind: native
category: POPULATION
status: stable
confidence: strong
---

# EnableAmbientRoadPopulation

Releases the calling game script's ambient road population suppression.

```lua
EnableAmbientRoadPopulation(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
EnableAmbientRoadPopulation()
```

See also: DisableAmbientRoadPopulation
