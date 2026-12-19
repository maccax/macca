---
name: IsMoveBlendRatioSprinting
kind: native
category: TASK
status: stable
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

Client only. A ratio of 2.001 or higher counts as sprinting, using single precision. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsMoveBlendRatioSprinting(1.0))
```

See also: IsMoveBlendRatioRunning
