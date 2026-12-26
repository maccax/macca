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
- `impactPoint` (vector3): Most likely where the impact is. The reference frame is not confirmed yet.
- `impactScale` (number): Scalar forwarded with the impact. Its unit is not confirmed yet.
- `impactDirection` (vector3): Most likely which way the impact goes. The reference frame is not confirmed yet.
- `mode` (integer): Glass effect mode. The available values are not confirmed yet.
- `effectOption` (boolean): True enables an additional context around the glass effect.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local function breakGlass(object, at)
    BreakEntityGlass(object, at, 1.0, vector3(0.0, 1.0, 0.0), 0)
end
```
