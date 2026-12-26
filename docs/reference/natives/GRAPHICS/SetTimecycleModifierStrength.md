---
name: SetTimecycleModifierStrength
kind: native
category: GRAPHICS
status: stable
confidence: strong
---

# SetTimecycleModifierStrength

Sets the blend strength of the active screen filter (a "timecycle modifier").

```lua
SetTimecycleModifierStrength(strength: number): void
```

## Parameters

- `strength` (number): Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is not confirmed yet. Seen in the game: 1.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTimecycleModifierStrength(1.0)
```

See also: ClearTimecycleModifier, SetTransitionOutOfTimecycleModifier, SetTransitionTimecycleModifier
