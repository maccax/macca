---
name: SetTransitionOutOfTimecycleModifier
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTransitionOutOfTimecycleModifier

Fades out the current screen filter (a "timecycle modifier") over the supplied interval.

```lua
SetTransitionOutOfTimecycleModifier(transitionTime: number): void
```

## Parameters

- `transitionTime` (number): Positive blend interval. The game divides its strength by this value. The time unit is not confirmed yet. Seen in the game: 3.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTransitionOutOfTimecycleModifier(3.0)
```

See also: ClearTimecycleModifier, SetTimecycleModifierStrength, SetTransitionTimecycleModifier
