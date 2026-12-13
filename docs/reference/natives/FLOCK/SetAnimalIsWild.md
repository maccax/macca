---
name: SetAnimalIsWild
kind: native
category: FLOCK
status: experimental
confidence: strong
---

# SetAnimalIsWild

Selects one of the animal’s two wild-state values and refreshes the setting when it changes.

```lua
SetAnimalIsWild(animal: Ped, wildState: integer): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `wildState` (integer): Only 0 and 1 are accepted. Which value maps to which behaviour needs confirmation.

## Returns

No return value.

## Notes

Client only.

See also: GetAnimalTuningBoolParam, SetAnimalTuningBoolParam, SetAnimalTuningFloatParam
