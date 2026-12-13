---
name: SetTimecycleModifierStrength
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetTimecycleModifierStrength

Sets the blend strength of the active timecycle modifier.

```lua
SetTimecycleModifierStrength(strength: number): void
```

## Parameters

- `strength` (number): Blend weight. Zero removes the contribution and 1 denotes full strength. The accepted interval is unconfirmed. Observed value 1.

## Returns

No return value.

## Notes

Client only.

See also: ClearTimecycleModifier, SetTransitionOutOfTimecycleModifier, SetTransitionTimecycleModifier
