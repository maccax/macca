---
name: GetSelectedMetroTrainAtAssignedPoint
kind: native
category: PED
status: experimental
confidence: strong
---

# GetSelectedMetroTrainAtAssignedPoint

Returns the selected metro train at its assigned route point or a null handle otherwise.

```lua
GetSelectedMetroTrainAtAssignedPoint(): Entity
```

## Returns

Returns the selected metro train at its assigned route point or a null handle otherwise.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetSelectedMetroTrainAtAssignedPoint())
```
