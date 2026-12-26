---
name: SetTransitionTimecycleModifier
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTransitionTimecycleModifier

Starts a transition to a screen filter (a "timecycle modifier"), by its name.

```lua
SetTransitionTimecycleModifier(modifierHash: Hash, transitionTime: number): void
```

## Parameters

- `modifierHash` (Hash): 32-bit name hash of the filter.
- `transitionTime` (number): Positive blend interval. The game divides its strength by this value. The time unit is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTransitionTimecycleModifier(modifierHash, 1.0)
```

See also: ClearTimecycleModifier, SetTimecycleModifierStrength, SetTransitionOutOfTimecycleModifier
