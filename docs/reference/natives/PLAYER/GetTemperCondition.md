---
name: GetTemperCondition
kind: native
category: PLAYER
status: stable
confidence: strong
---

# GetTemperCondition

Reads a protagonist's temper condition. Zero is the ordinary condition and also the fallback for a missing record.

```lua
GetTemperCondition(characterHash: Hash): integer
```

## Parameters

- `characterHash` (Hash): Protagonist name or hash. Use 0x257E5BAC or 0x2FE5AF54, the two main characters.

## Returns

Condition code: 0 for ordinary, 1 and 2 for distressed variants, 3 for irredeemable.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetTemperCondition(characterHash))
```

See also: GetTemperLevel, GetTemperValue, SetTemperValue, SetTemperCondition
