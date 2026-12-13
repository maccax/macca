---
name: SetEntityHeading
kind: native
category: ENTITY
status: stable
confidence: verified
---

# SetEntityHeading

Sets the entity’s heading in radians.

```lua
SetEntityHeading(entity: Entity, heading: number): void
```

## Parameters

- `entity` (Entity): World entity to inspect or modify.
- `heading` (number): Heading in radians. One full turn is 2π.

## Returns

No return value.

## Notes

Client only.

## Example

```lua
SetEntityHeading(PlayerPedId(), math.rad(90))
```

See also: GetEntityRotation, GetEntityHeading
