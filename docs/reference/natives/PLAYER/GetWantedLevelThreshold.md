---
name: GetWantedLevelThreshold
kind: native
category: PLAYER
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetWantedLevelThreshold(0))
```

See also: IsPlayerWantedLevelGreater, SetMaxWantedLevel2
