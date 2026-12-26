---
name: SetAnimalTuningBoolParam
kind: native
category: FLOCK
status: stable
confidence: strong
---

# SetAnimalTuningBoolParam

Sets a Boolean tuning parameter on the animal.

```lua
SetAnimalTuningBoolParam(animal: Ped, boolTuning: integer, enabled: boolean): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `boolTuning` (integer): Boolean tuning index, 0-119. Index 57 occurs. The setting names are not confirmed yet.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAnimalTuningBoolParam(PlayerPedId(), 0, true)
```

See also: GetAnimalTuningBoolParam, SetAnimalTuningFloatParam, SetAnimalIsWild
