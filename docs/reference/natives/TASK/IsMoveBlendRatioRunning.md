---
name: IsMoveBlendRatioRunning
kind: native
category: TASK
status: stable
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

Client only. Running includes 1.501 and excludes 2.001, using single-precision comparisons. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMoveBlendRatioRunning(1.0))
```

See also: IsMoveBlendRatioSprinting
