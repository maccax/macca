---
name: SetSecondaryWantedLimit
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetSecondaryWantedLimit

Updates the secondary wanted-level cap. A negative input restores the configured value.

```lua
SetSecondaryWantedLimit(limit: integer): void
```

## Parameters

- `limit` (integer): Secondary wanted limit. A negative value restores the configured limit. This is not a star count.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetSecondaryWantedLimit(0)
```

See also: IsPlayerWantedLevelGreater, GetWantedLevelThreshold
