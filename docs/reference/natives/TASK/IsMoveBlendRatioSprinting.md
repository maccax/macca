---
name: IsMoveBlendRatioSprinting
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsMoveBlendRatioSprinting

Tests whether a movement blend ratio reaches the sprint threshold.

```lua
IsMoveBlendRatioSprinting(moveBlendRatio: number): boolean
```

## Parameters

- `moveBlendRatio` (number): Gait blend ratio. Sprinting starts at 2.001 inclusive.

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. A ratio of 2.001 or higher counts as sprinting, using single precision.

See also: IsMoveBlendRatioRunning
