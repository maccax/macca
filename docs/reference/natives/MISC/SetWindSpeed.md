---
name: SetWindSpeed
kind: native
category: MISC
status: stable
confidence: strong
---

# SetWindSpeed

Meant to set the wind speed. In this version of the game it changes nothing: the weather sets the wind.

```lua
SetWindSpeed(windSpeed: number): void
```

## Parameters

- `windSpeed` (number): Wind speed override. A negative value releases it. Physical speed units are not confirmed yet.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; tried on 2 January 2027 with 0, 0.01, 12 and -1, once and at every frame: GetWindSpeed keeps following the weather, between 1.6 and 2.6.

## Example

```lua
-- changes nothing in this version: pick a windier weather instead
SetWindSpeed(12.0)
```
