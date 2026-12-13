---
name: SetAnimalTuningBoolParam
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# SetAnimalTuningBoolParam

Sets a Boolean tuning parameter on the animal.

```lua
SetAnimalTuningBoolParam(animal: Ped, boolTuning: integer, enabled: boolean): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `boolTuning` (integer): Boolean tuning index, 0 to 119. Index 57 occurs. The setting names are unconfirmed.
- `enabled` (boolean): True enables the named setting and false clears it.

## Returns

No return value.

## Notes

Client only.

See also: GetAnimalTuningBoolParam, SetAnimalTuningFloatParam, SetAnimalIsWild
