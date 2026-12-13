---
name: GetGameTimerNonScaledClipped
kind: native
category: MISC
status: stable
confidence: strong
---

# GetGameTimerNonScaledClipped

Reads the game timer before simulation time scaling, with the time step subject to clipping.

```lua
GetGameTimerNonScaledClipped(): integer
```

## Returns

Elapsed milliseconds on the unscaled, clipped game clock.

## Notes

Client only. Compare with GET_GAME_TIMER to observe the effect of simulation time scaling.

## Example

```lua
print(GetGameTimerNonScaledClipped())
```

See also: GET_GAME_TIMER, GetFrameTime
