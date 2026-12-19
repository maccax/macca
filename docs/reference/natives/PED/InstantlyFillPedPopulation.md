---
name: InstantlyFillPedPopulation
kind: native
category: PED
status: stable
confidence: strong
---

# InstantlyFillPedPopulation

Requests immediate filling of the ambient population.

```lua
InstantlyFillPedPopulation(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
InstantlyFillPedPopulation()
```

See also: IsInstantlyFillPedPopulationFinished
