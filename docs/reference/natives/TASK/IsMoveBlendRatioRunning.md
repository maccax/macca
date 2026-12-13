---
name: IsMoveBlendRatioRunning
kind: native
category: TASK
status: experimental
confidence: verified
---

# IsMoveBlendRatioRunning

Tests whether a movement blend ratio lies in the running band.

```lua
IsMoveBlendRatioRunning(moveBlendRatio: number): boolean
```

## Parameters

- `moveBlendRatio` (number): Gait blend ratio. Running covers [1.501, 2.001).

## Returns

true when the operation reports success, otherwise false.

## Notes

Client only. Running includes 1.501 and excludes 2.001, using single-precision comparisons.

See also: IsMoveBlendRatioSprinting
