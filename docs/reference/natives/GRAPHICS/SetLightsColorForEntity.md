---
name: SetLightsColorForEntity
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetLightsColorForEntity

Changes the RGB colour of lights associated with an entity.

```lua
SetLightsColorForEntity(entity: Entity, red: integer, green: integer, blue: integer): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `red` (integer): Red intensity in byte units, 0 to 255.
- `green` (integer): Green intensity in byte units, 0 to 255.
- `blue` (integer): Blue intensity in byte units, 0 to 255.

## Returns

No return value.

## Notes

Client only.

See also: GetColorFromName, DrawRectRt, DrawLightWithRange, BlockPickupObjectLight
