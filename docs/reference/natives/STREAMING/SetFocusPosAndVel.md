---
name: SetFocusPosAndVel
kind: native
category: STREAMING
status: stable
confidence: strong
---

# SetFocusPosAndVel

Moves the streaming focus to a position with an expected velocity.

```lua
SetFocusPosAndVel(position: vector3, velocity: vector3): void
```

## Parameters

- `position` (vector3): World-space location as x, y and z in world distance units.
- `velocity` (vector3): Velocity vector used to anticipate streaming around the focus. The time base is unconfirmed.

## Returns

No return value.

## Notes

Client only. Seen in game on 18/12/2026: with a camera far from the player, the scenery around it is sharper. Call ClearFocus when the camera comes back. The game fills its places of extras (passers-by, spectators) only within about sixty metres of the player, or of this point: moved from sixty to sixty metres, it filled a whole grandstand. About 120 people at most around the player, whatever the density a script asks for (seen in game on 24/12/2026).

## Example

```lua
-- A camera filming far from the player: the world loads around what it shows.
SetFocusPosAndVel(vector3(-2031.6, -5686.0, 3.0), vector3(0.0, 0.0, 0.0))
-- When the camera comes back to the player.
ClearFocus()
```

See also: ClearFocus, SetFocusEntity
