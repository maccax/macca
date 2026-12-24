---
name: SetEntityScreenOn
kind: native
category: GRAPHICS
status: stable
confidence: verified
---

# SetEntityScreenOn

Turns the screen of an object on or off.

```lua
SetEntityScreenOn(entity: Entity, on: boolean): void
```

## Parameters

- `entity` (Entity): An object with a screen.
- `on` (boolean): true: on. false: off, the screen is black.

## Notes

Client only. Tried in the game on 24/12/2026.

## Example

```lua
-- client: the closest television goes off
local tv = GetClosestObjectOfType(GetEntityCoords(PlayerPedId()), 10.0, 'prop_am_tv_01a', false)
if tv ~= 0 then SetEntityScreenOn(tv, false) end
```

See also: SetEntityBinkMovie
