---
name: AddPropToMinimap
kind: native
category: MAP
status: experimental
confidence: probable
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
- `rotationAngle` (integer): Orientation angle. The angular unit and positive direction are unconfirmed. Observed examples include 0.
- `mapLayer` (integer): Selector forwarded with the minimap prop. Its layer mapping is unconfirmed.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
