---
name: SetAnimalTuningFloatParam
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# SetAnimalTuningFloatParam

Sets a floating-point tuning parameter on the animal.

```lua
SetAnimalTuningFloatParam(animal: Ped, floatTuning: integer, tuningValue: number): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `floatTuning` (integer): Floating-point tuning index, 0 to 94. The setting names and units are unconfirmed.
- `tuningValue` (number): Value to store. Units and range depend on the selected setting.

## Returns

No return value.

## Notes

Client only.

See also: GetAnimalTuningBoolParam, SetAnimalTuningBoolParam, SetAnimalIsWild
