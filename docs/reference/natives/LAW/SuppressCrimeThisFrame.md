---
name: SuppressCrimeThisFrame
kind: native
category: LAW
status: stable
confidence: strong
---

# SuppressCrimeThisFrame

Configures crime suppression for the player in the current frame.

```lua
SuppressCrimeThisFrame(playerPed: Ped, crimeKey: Hash, maxCount: integer, minCount: integer, suppressionOption: integer = 0): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `crimeKey` (Hash): Crime category lookup key.
- `maxCount` (integer): Suppression record capacity. The upper test is 8 and the value must be at least minCount. Zero is attested.
- `minCount` (integer): Secondary suppression threshold at or below maxCount. Zero is attested.
- `suppressionOption` (integer): Additional suppression setting stored with the record. -1 is attested. Examples include 0xFFFFFFFF.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SuppressCrimeThisFrame(PlayerPedId(), crimeKey, 0, 0, 0)
```

See also: NumCrimesSuppressed
