---
name: NumCrimesSuppressed
kind: native
category: LAW
status: experimental
confidence: strong
---

# NumCrimesSuppressed

Counts suppressed crimes for the player. A zero crime key requests the total.

```lua
NumCrimesSuppressed(playerPed: Ped, crimeKey: Hash): integer
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `crimeKey` (Hash): Crime category lookup key.

## Returns

Number of suppressed crimes, or zero if unavailable.

## Notes

Client only.

See also: SuppressCrimeThisFrame
