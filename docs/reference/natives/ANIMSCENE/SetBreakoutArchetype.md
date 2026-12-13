---
name: SetBreakoutArchetype
kind: native
category: ANIMSCENE
status: experimental
confidence: probable
---

# SetBreakoutArchetype

Applies a breakout archetype to an eligible scene entity and returns the operation's result code. Zero is returned for an ineligible entity.

```lua
SetBreakoutArchetype(entity: Entity, archetypeKey: integer): integer
```

## Parameters

- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.
- `archetypeKey` (integer): Identifier selecting the breakout archetype. Accepted keys are unconfirmed.

## Returns

Operation result code, or zero when unavailable.

See also: IsEntityPlayingAnimScene
