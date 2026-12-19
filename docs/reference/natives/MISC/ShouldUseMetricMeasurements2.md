---
name: ShouldUseMetricMeasurements2
kind: native
category: MISC
status: stable
confidence: strong
---

# ShouldUseMetricMeasurements2

Reports whether the current measurement preference is metric.

```lua
ShouldUseMetricMeasurements2(): boolean
```

## Returns

True if the current measurement preference is metric, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ShouldUseMetricMeasurements2())
```
