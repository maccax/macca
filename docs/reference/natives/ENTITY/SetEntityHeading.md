---
name: SetEntityHeading
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityHeading

Sets the entity's heading in radians.

```lua
SetEntityHeading(entity: Entity, heading: number): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `heading` (number): Heading in radians. One full turn is 2π.

## Returns

No return value.

## Notes

Client and server. In radians. On a moving vehicle, followed by SetEntityVelocity the same tick, the vehicle keeps its speed (checked in game on 19/12/2026); the other order was not tried. On the server: done in the game of the player who simulates the entity; returns true when it was sent, false when nobody simulates it.

## Example

```lua
SetEntityHeading(PlayerPedId(), math.rad(90))
```

See also: GetEntityRotation, GetEntityHeading
