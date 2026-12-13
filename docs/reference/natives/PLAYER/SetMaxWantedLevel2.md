---
name: SetMaxWantedLevel2
kind: native
category: PLAYER
status: experimental
confidence: probable
---

# SetMaxWantedLevel2

Updates the secondary wanted-level cap. A negative input restores the configured value.

```lua
SetMaxWantedLevel2(wantedLevel: integer): void
```

## Parameters

- `wantedLevel` (integer): Secondary wanted-system setting. A negative value restores the configured default. The mapping to displayed stars is unresolved. Observed values include 17010, 20000.

## Returns

No return value.

## Notes

Experimental.

See also: IsPlayerWantedLevelGreater, GetWantedLevelThreshold
