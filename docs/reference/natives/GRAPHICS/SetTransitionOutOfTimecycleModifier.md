---
name: SetTransitionOutOfTimecycleModifier
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetTransitionOutOfTimecycleModifier

Fades out the current timecycle modifier over the supplied interval.

```lua
SetTransitionOutOfTimecycleModifier(transitionTime: number): void
```

## Parameters

- `transitionTime` (number): Positive blend interval. The game divides its strength by this value. The time unit is unconfirmed. Observed value 3.

## Returns

No return value.

## Notes

Client only.

See also: ClearTimecycleModifier, SetTimecycleModifierStrength, SetTransitionTimecycleModifier
