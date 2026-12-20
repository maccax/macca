---
name: AddBlipForEntity
kind: function
category: MAP
status: stable
confidence: verified
---

# AddBlipForEntity

Puts a blip on something that moves.

```lua
AddBlipForEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): The entity.

## Returns

The blip.

## Notes

Client only. With the style blip_style_activity; change its icon with SetBlipSprite. The function of the previous game, done with the natives of the game. Seen in game on 20/12/2026.

## Example

```lua
local blip = AddBlipForEntity(vehicle)
```

See also: AddBlipForCoord, SetBlipSprite, RemoveBlip
