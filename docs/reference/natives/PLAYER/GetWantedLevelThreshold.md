---
name: GetWantedLevelThreshold
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetWantedLevelThreshold

Reads the threshold associated with a wanted level.

```lua
GetWantedLevelThreshold(wantedLevel: integer): integer
```

## Parameters

- `wantedLevel` (integer): Wanted-level value or threshold in the game's wanted-level scale. Observed values include 2, 6.

## Returns

Threshold associated with a wanted level.

## Notes

Client only.

See also: IsPlayerWantedLevelGreater, SetMaxWantedLevel2
