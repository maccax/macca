---
name: SetMapAreaCenterAndRadius
kind: native
category: MAP
status: experimental
confidence: probable
---

# SetMapAreaCenterAndRadius

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Sets an area center and radius on the map controller. The active mode determines how it is shown.

```lua
SetMapAreaCenterAndRadius(center: vector3, radius: number): void
```

## Parameters

- `center` (vector3): World position on all three axes.
- `radius` (number): Area radius, unit not confirmed yet.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetMapAreaCenterAndRadius(GetEntityCoords(PlayerPedId()), 1.0)
```
