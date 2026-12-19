---
name: ShouldUseMetricTemperature
kind: native
category: MISC
status: stable
confidence: strong
---

# ShouldUseMetricTemperature

Reports whether temperatures are displayed in metric units.

```lua
ShouldUseMetricTemperature(): boolean
```

## Returns

True if temperatures are displayed in metric units, otherwise false.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(ShouldUseMetricTemperature())
```
