---
name: GetAnimalTuningBoolParam
kind: native
category: FLOCK
status: experimental
confidence: verified
---

# GetAnimalTuningBoolParam

Reads a Boolean tuning parameter on an animal. Returns false when the parameter or component is unavailable.

```lua
GetAnimalTuningBoolParam(animal: Ped, boolTuning: integer): boolean
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `boolTuning` (integer): Boolean tuning index, 0 to 119. Index 57 occurs. The setting names are unconfirmed.

## Returns

Current Boolean setting, or false when unavailable.

## Notes

Client only.

See also: SetAnimalTuningBoolParam, SetAnimalTuningFloatParam, SetAnimalIsWild
