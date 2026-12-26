---
name: SetEntityAlpha
kind: native
category: ENTITY
status: stable
confidence: strong
---

# SetEntityAlpha

Sets the entity's opacity.

```lua
SetEntityAlpha(entity: Entity, alpha: integer, alphaOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `alpha` (integer): Opacity, from 0 (invisible) to 255 (opaque).
- `alphaOption` (boolean): Pass false. With true, a vehicle disappears whatever the opacity.

## Returns

On the client: nothing. On the server: true when the request was sent to the game that simulates it, false when nobody does.

## Notes

Client and server. The change is not even: a vehicle stays opaque down to about 100, is see-through at 90 and 80, and almost invisible at 50. Seen in game. ResetEntityAlpha puts it back. On a vehicle just created, 255 does not shorten the second it takes to appear. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. A ped is almost gone at 60. What it holds stays opaque. On your own ped, or the vehicle you drive, the other players see it too, within half a second (the server can turn that off: sync_opacity).

## Example

```lua
local car = GetVehiclePedIsUsing(PlayerPedId())
if car ~= 0 then SetEntityAlpha(car, 85, false) end
```

See also: GetEntityAlpha, ResetEntityAlpha, SetEntityVisible
