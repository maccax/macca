---
name: Unnamed_13853
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# Unnamed_13853

Adds an offset to a radio station's accumulated time when its time adjustment is unlocked. The boolean reports whether the offset was applied.

```lua
Unnamed_13853(stationKey: integer, timeOffset: number): boolean
```

## Parameters

- `stationKey` (integer): 32-bit station identifier, observed as the result of a radio station name lookup.
- `timeOffset` (number): Signed offset added to the station clock. Both signs occur. An offset of 3600 is consistent with seconds, but the unit is unverified. Observed values (3600).

## Returns

Boolean result of the test.

Nobody knows its real name yet: `Unnamed_13853` is a placeholder. An idea? Open an issue.
