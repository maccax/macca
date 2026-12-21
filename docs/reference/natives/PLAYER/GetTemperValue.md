---
name: GetTemperValue
kind: native
category: PLAYER
status: stable
confidence: verified
---

# GetTemperValue

Reads the protagonist's raw temper score, including negative values. Returns zero if the record is missing.

```lua
GetTemperValue(characterHash: Hash): number
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use 0x257E5BAC or 0x2FE5AF54, the two main characters.

## Returns

Raw temper score, or zero if unavailable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTemperValue(characterHash))
```

See also: GetTemperLevel, GetTemperCondition, SetTemperValue, SetTemperCondition
