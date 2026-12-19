---
name: IsInstantlyFillPedPopulationFinished
kind: native
category: PED
status: stable
confidence: strong
---

# IsInstantlyFillPedPopulationFinished

Checks whether the immediate ped population fill operation has finished.

```lua
IsInstantlyFillPedPopulationFinished(): boolean
```

## Returns

true if the immediate ped population fill operation has finished, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsInstantlyFillPedPopulationFinished())
```

See also: InstantlyFillPedPopulation
