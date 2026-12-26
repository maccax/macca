---
name: ClearTimecycleModifier
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# ClearTimecycleModifier

Clears the active screen filter (a "timecycle modifier") and its transition state.

```lua
ClearTimecycleModifier(): void
```

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearTimecycleModifier()
```

See also: SetTimecycleModifierStrength, SetTransitionOutOfTimecycleModifier, SetTransitionTimecycleModifier
