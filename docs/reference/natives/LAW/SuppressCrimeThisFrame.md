---
name: SuppressCrimeThisFrame
kind: native
category: LAW
status: experimental
confidence: probable
---

# SuppressCrimeThisFrame

Configures crime suppression for the player in the current frame.

```lua
SuppressCrimeThisFrame(playerPed: Ped, crimeKey: Hash, maxCount: integer, minCount: integer, suppressionOption: integer): void
```

## Parameters

- `playerPed` (Ped): Current player character, normally PlayerPedId().
- `crimeKey` (Hash): Crime category lookup key.
- `maxCount` (integer): Suppression record capacity. The upper test is 8 and the value must be at least minCount. Zero is attested.
- `minCount` (integer): Secondary suppression threshold at or below maxCount. Zero is attested.
- `suppressionOption` (integer): Additional suppression setting stored with the record. −1 is attested. Examples: 0xFFFFFFFF.

## Returns

No return value.

See also: NumCrimesSuppressed
