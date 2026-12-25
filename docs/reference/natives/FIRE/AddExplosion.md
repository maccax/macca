---
name: AddExplosion
kind: native
category: FIRE
status: stable
confidence: verified
---

# AddExplosion

Creates an explosion at a world position.

```lua
AddExplosion(position: vector3, explosionType: integer, damageScale: number, audible: boolean, invisible: boolean, shakeScale: number = 1.0): void
```

## Parameters

- `position` (vector3): The place in the world.
- `explosionType` (integer): What explodes, from 0 to 67: [explosions.md](../../explosions.md) has the list, with their damage and their radius. Seen from 38 metres: 6 a tall burst, 7, 11, 15 and 17 large ones, 8, 12, 18 and 34 a ball of fire that rises, 22 a red and green firework; 9, 10, 14, 23, 28, 30 and 37 show almost nothing.
- `damageScale` (number): How much it hurts, 1.0 for the normal damage.
- `audible` (boolean): true to hear it.
- `invisible` (boolean): false to see it.
- `shakeScale` (number, 1.0 by default): How much it shakes the camera.

## Returns

No return value.

## Notes

Client only. Seen in game on 23/12/2026, types 0 to 40. With damageScale at 0 it still pushes, a player fell off a roof, and no flame shows: give it damage to see it (25/12/2026).

## Example

```lua
-- twenty metres in front of the player: they can be hurt, stay back
local place = GetOffsetFromEntityInWorldCoords(PlayerPedId(), vector3(0.0, 20.0, 0.0))
AddExplosion(place, 0, 1.0, true, false)
```

See also: AddOwnedExplosion, AddExplosionWithUserVfx, IsExplosionInSphere
