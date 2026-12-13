---
name: SetTransitionTimecycleModifier
kind: native
category: GRAPHICS
status: experimental
confidence: strong
---

# SetTransitionTimecycleModifier

Starts a transition to a named timecycle modifier.

```lua
SetTransitionTimecycleModifier(modifierHash: Hash, transitionTime: number): void
```

## Parameters

- `modifierHash` (Hash): 32-bit name hash of the target timecycle modifier.
- `transitionTime` (number): Positive blend interval. The game divides its strength by this value. The time unit is unconfirmed.

## Returns

No return value.

## Notes

Client only.

See also: ClearTimecycleModifier, SetTimecycleModifierStrength, SetTransitionOutOfTimecycleModifier
