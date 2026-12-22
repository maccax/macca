---
name: IsEntityUpright
kind: native
category: ENTITY
status: stable
confidence: verified
---

# IsEntityUpright

Tests whether the entity's up axis lies within the requested tilt from vertical.

```lua
IsEntityUpright(entity: Entity, maxTilt: number): boolean
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `maxTilt` (number): Tilt tolerance in degrees. The vertical component is compared with the greater of zero and the cosine of this angle. Observed values (1.5707964).

## Returns

True if the entity's up axis lies within the requested tilt from vertical.

## Notes

Client only. A tilt of 90 accepts an entity on its side within floating-point tolerance. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own. Angles in degrees since Macca 0.4.8: Macca converts them for the game, which counts in radians.

## Example

```lua
print(IsEntityUpright(PlayerPedId(), 60.0))
```
