---
name: ClearPopulationDistanceCountdown
kind: native
category: POPULATION
status: stable
confidence: strong
---

# ClearPopulationDistanceCountdown

Cancels a population countdown and clears the associated distance threshold.

```lua
ClearPopulationDistanceCountdown(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPopulationDistanceCountdown()
```
