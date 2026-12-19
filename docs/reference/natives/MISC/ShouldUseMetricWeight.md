---
name: ShouldUseMetricWeight
kind: native
category: MISC
status: stable
confidence: strong
---

# ShouldUseMetricWeight

Reports whether the display preference uses metric units for weight.

```lua
ShouldUseMetricWeight(): boolean
```

## Returns

True if the display preference uses metric units for weight, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ShouldUseMetricWeight())
```
