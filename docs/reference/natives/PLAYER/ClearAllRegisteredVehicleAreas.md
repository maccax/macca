---
name: ClearAllRegisteredVehicleAreas
kind: native
category: PLAYER
status: stable
confidence: verified
---

# ClearAllRegisteredVehicleAreas

Clears the slots of every vehicle area in the active registry.

```lua
ClearAllRegisteredVehicleAreas(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearAllRegisteredVehicleAreas()
```
