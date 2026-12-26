---
name: DoesScriptKeyListContainValue
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# DoesScriptKeyListContainValue

Checks whether the list selected by two keys in the current context contains the requested value.

```lua
DoesScriptKeyListContainValue(firstKey: uint32, secondKey: uint32, value: uint32): boolean
```

## Parameters

- `firstKey` (uint32): First lookup key.
- `secondKey` (uint32): Second lookup key.
- `value` (uint32): 32-bit value to find.

## Returns

True if the list selected by both keys in the current context contains the value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(DoesScriptKeyListContainValue(0, 0, 0))
```
