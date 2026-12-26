---
name: SetBreakoutArchetype
kind: native
category: ANIMSCENE
status: stable
confidence: strong
---

# SetBreakoutArchetype

Applies a breakout archetype to an eligible scene entity and returns the operation's result code. Zero is returned for an ineligible entity.

```lua
SetBreakoutArchetype(entity: Entity, archetypeKey: integer): integer
```

## Parameters

- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.
- `archetypeKey` (integer): Identifier selecting the breakout archetype. Accepted keys are not confirmed yet.

## Returns

Operation result code, or zero when unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(SetBreakoutArchetype(PlayerPedId(), 0))
```

See also: IsEntityPlayingAnimScene
