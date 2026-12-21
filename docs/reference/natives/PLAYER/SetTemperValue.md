---
name: SetTemperValue
kind: native
category: PLAYER
status: stable
confidence: verified
---

# SetTemperValue

Writes the protagonist's raw temper score. GetTemperLevel reflects the score's band.

```lua
SetTemperValue(characterHash: Hash, temperScore: number): void
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use 0x257E5BAC or 0x2FE5AF54, the two main characters.
- `temperScore` (number): Unitless temper score, including negative values. A complete valid interval is unconfirmed.

## Returns

No return value.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetTemperValue(characterHash, 1.0)
```

See also: GetTemperLevel, GetTemperCondition, GetTemperValue, SetTemperCondition
