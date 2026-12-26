---
name: SetAnimalTuningFloatParam
kind: native
category: FLOCK
status: stable
confidence: strong
---

# SetAnimalTuningFloatParam

Sets a floating-point tuning parameter on the animal.

```lua
SetAnimalTuningFloatParam(animal: Ped, floatTuning: integer, tuningValue: number): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `floatTuning` (integer): Floating-point tuning index, 0-94. The setting names and units are not confirmed yet.
- `tuningValue` (number): Value to store. Units and range depend on the selected setting.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAnimalTuningFloatParam(PlayerPedId(), 0, 1.0)
```

See also: GetAnimalTuningBoolParam, SetAnimalTuningBoolParam, SetAnimalIsWild
