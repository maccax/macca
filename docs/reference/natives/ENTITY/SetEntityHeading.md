---
name: SetEntityHeading
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityHeading

Sets the entity's heading in degrees.

```lua
SetEntityHeading(entity: Entity, heading: number): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `heading` (number): Heading in degrees. One full turn is 360.

## Returns

No return value.

## Notes

Client and server. In degrees. Just after a teleport, a character finishes landing: its heading still moves by some forty degrees during half a second. Set it once the character stands still (measured in game on 22/12/2026). On a moving vehicle, followed by SetEntityVelocity the same tick, the vehicle keeps its speed (checked in game on 19/12/2026); the other order was not tried. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
SetEntityHeading(PlayerPedId(), 90.0) -- face west
```

See also: GetEntityRotation, GetEntityHeading
