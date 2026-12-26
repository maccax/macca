---
name: GetSelectedMetroTrainAtAssignedPoint
kind: native
category: PED
status: stable
confidence: strong
---

# GetSelectedMetroTrainAtAssignedPoint

Returns the selected metro train at its assigned route point or a null handle otherwise.

```lua
GetSelectedMetroTrainAtAssignedPoint(): Entity
```

## Returns

The selected metro train if at its assigned route point, or a null handle otherwise.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetSelectedMetroTrainAtAssignedPoint())
```
