---
name: ClearPopulationThreshold
kind: native
category: POPULATION
status: stable
confidence: strong
---

# ClearPopulationThreshold

Clears a shared population threshold. One update path otherwise raises this field to the larger of its current value and the incoming threshold.

```lua
ClearPopulationThreshold(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearPopulationThreshold()
```
