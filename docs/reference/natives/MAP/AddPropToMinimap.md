---
name: AddPropToMinimap
kind: native
category: MAP
status: stable
confidence: verified
---

# AddPropToMinimap

Adds a prop representation to a minimap layer at horizontal coordinates.

```lua
AddPropToMinimap(propId: int64, worldX: number, worldY: number, rotationAngle: integer, mapLayer: integer): void
```

## Parameters

- `propId` (int64): 64-bit identifier of a minimap prop.
- `worldX` (number): Horizontal world coordinate in distance units along the indicated axis.
- `worldY` (number): Horizontal world coordinate in distance units along the indicated axis.
- `rotationAngle` (integer): Orientation angle. The angular unit and positive direction are not confirmed yet. Seen in the game: 0.
- `mapLayer` (integer): Selector forwarded with the minimap prop. Its layer mapping is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
AddPropToMinimap(0, 1.0, 1.0, 0, 0)
```
