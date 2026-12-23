---
name: BreakEntityGlass
kind: native
category: PHYSICS
status: stable
confidence: probable
---

# BreakEntityGlass

Applies a glass-breaking effect to the entity.

```lua
BreakEntityGlass(entity: Entity, impactPoint: vector3, impactScale: number, impactDirection: vector3, mode: integer, effectOption: boolean = false): void
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.
- `impactPoint` (vector3): Proposed impact point or direction. The reference frame is unconfirmed.
- `impactScale` (number): Scalar forwarded with the impact. Its unit is unconfirmed.
- `impactDirection` (vector3): Proposed impact point or direction. The reference frame is unconfirmed.
- `mode` (integer): Glass effect mode. The available values are unconfirmed.
- `effectOption` (boolean): True enables an additional context around the glass effect.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BreakEntityGlass(PlayerPedId(), GetEntityCoords(PlayerPedId()), 1.0, GetEntityCoords(PlayerPedId()), 0, true)
```
