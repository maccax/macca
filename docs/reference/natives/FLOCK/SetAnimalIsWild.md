---
name: SetAnimalIsWild
kind: native
category: FLOCK
status: stable
confidence: strong
---

# SetAnimalIsWild

Selects one of the animal's two wild-state values and refreshes the setting when it changes.

```lua
SetAnimalIsWild(animal: Ped, wildState: integer): void
```

## Parameters

- `animal` (Ped): Existing animal ped with the relevant behaviour component.
- `wildState` (integer): Only 0 and 1 are accepted. Which value maps to which behaviour needs confirmation.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetAnimalIsWild(PlayerPedId(), 0)
```

See also: GetAnimalTuningBoolParam, SetAnimalTuningBoolParam, SetAnimalTuningFloatParam
