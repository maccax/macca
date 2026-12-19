---
name: StopControlShake
kind: native
category: PAD
status: stable
confidence: strong
---

# StopControlShake

Stops controller vibration for the selected input group.

```lua
StopControlShake(controlGroup: integer): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route. Observed literals include 2.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
StopControlShake(0)
```

See also: IsUsingKeyboardAndMouse, GetControlUnboundNormal, GetControlHowLongAgo
