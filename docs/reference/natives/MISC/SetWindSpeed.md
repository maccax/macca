---
name: SetWindSpeed
kind: native
category: MISC
status: stable
confidence: strong
---

# SetWindSpeed

Sets wind speed. A negative value clears the override.

```lua
SetWindSpeed(windSpeed: number): void
```

## Parameters

- `windSpeed` (number): Wind speed override. A negative value releases it. Physical speed units are unconfirmed.

## Returns

No direct return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- a strong wind, then the usual one
SetWindSpeed(12.0)
```
