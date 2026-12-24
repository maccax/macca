---
name: NumCrimesSuppressed
kind: native
category: LAW
status: stable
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

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
-- how many crimes the police ignores at the moment
print(NumCrimesSuppressed(PlayerPedId(), 0))
```

See also: SuppressCrimeThisFrame
