---
name: SetControlShake
kind: native
category: PAD
status: stable
confidence: strong
---

# SetControlShake

Requests controller vibration for a duration and strength.

```lua
SetControlShake(controlGroup: integer, durationMs: integer, intensity: integer): void
```

## Parameters

- `controlGroup` (integer): Input group index. Groups 0 and 1 have distinct routes. Group 2 uses the fallback route.
- `durationMs` (integer): Requested vibration duration. Milliseconds are the expected unit. The scale and maximum still need a timed test. Use a nonnegative duration.
- `intensity` (integer): Strength in steps of 1/256. Use 0 through 256. Values above 256 discard the request.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetControlShake(0, 2000, 0)
```

See also: IsLookInverted, IsControlReleased, IsControlJustReleased
