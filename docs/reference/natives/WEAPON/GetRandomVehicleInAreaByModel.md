---
name: GetRandomVehicleInAreaByModel
kind: native
category: WEAPON
status: experimental
confidence: strong
---

# GetRandomVehicleInAreaByModel

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Searches a horizontal rectangle for a vehicle using a random start and a model filter.

```lua
GetRandomVehicleInAreaByModel(minX: number, minY: number, maxX: number, maxY: number, modelId: int64): Entity
```

## Parameters

- `minX` (number): Horizontal world coordinate.
- `minY` (number): Horizontal world coordinate.
- `maxX` (number): Horizontal world coordinate.
- `maxY` (number): Horizontal world coordinate.
- `modelId` (int64): 64-bit model ID, zero for no filter.

## Returns

Searches a horizontal rectangle for a vehicle using a random start and a model filter.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
GetRandomVehicleInAreaByModel(minX, minY, maxX, maxY, modelId)
```
