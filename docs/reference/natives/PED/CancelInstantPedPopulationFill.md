---
name: CancelInstantPedPopulationFill
kind: native
category: PED
status: stable
confidence: verified
---

# CancelInstantPedPopulationFill

Stops an active instant ped population fill.

```lua
CancelInstantPedPopulationFill(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
CancelInstantPedPopulationFill()
```
