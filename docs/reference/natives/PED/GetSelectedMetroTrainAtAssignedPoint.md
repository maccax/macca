---
name: GetSelectedMetroTrainAtAssignedPoint
kind: native
category: PED
status: experimental
confidence: strong
---

# GetSelectedMetroTrainAtAssignedPoint

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
