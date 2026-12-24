---
name: SetLightsColorForEntity
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetLightsColorForEntity

Changes the RGB colour of lights associated with an entity.

```lua
SetLightsColorForEntity(entity: Entity, red: integer, green: integer, blue: integer): void
```

## Parameters

- `entity` (Entity): Current world entity handle.
- `red` (integer): Red intensity in byte units, 0-255.
- `green` (integer): Green intensity in byte units, 0-255.
- `blue` (integer): Blue intensity in byte units, 0-255.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetLightsColorForEntity(PlayerPedId(), 247, 86, 145)
```

See also: GetColorFromName, DrawRectRt, DrawLightWithRange, BlockPickupObjectLight
