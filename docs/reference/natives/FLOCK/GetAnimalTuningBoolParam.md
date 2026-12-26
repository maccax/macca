---
name: GetAnimalTuningBoolParam
kind: native
category: FLOCK
status: stable
confidence: verified
---

# GetAnimalTuningBoolParam

Reads a Boolean tuning parameter on an animal. Returns false when the parameter or component is unavailable.

```lua
GetAnimalTuningBoolParam(animal: Ped, boolTuning: integer): boolean
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `boolTuning` (integer): Boolean tuning index, 0-119. Index 57 occurs. The setting names are not confirmed yet.

## Returns

Current Boolean setting, or false when unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetAnimalTuningBoolParam(PlayerPedId(), 0))
```

See also: SetAnimalTuningBoolParam, SetAnimalTuningFloatParam, SetAnimalIsWild
