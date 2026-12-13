---
name: SetWindSpeed
kind: native
category: MISC
status: experimental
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

Client only.
