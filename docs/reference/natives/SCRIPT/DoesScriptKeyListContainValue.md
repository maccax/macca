---
name: DoesScriptKeyListContainValue
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# DoesScriptKeyListContainValue

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Checks whether the list selected by two keys in the current context contains the requested value.

```lua
DoesScriptKeyListContainValue(firstKey: uint32, secondKey: uint32, value: uint32): boolean
```

## Parameters

- `firstKey` (uint32): First lookup key.
- `secondKey` (uint32): Second lookup key.
- `value` (uint32): 32-bit value to find.

## Returns

Checks whether the list selected by two keys in the current context contains the requested value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- firstKey: first lookup key
-- secondKey: second lookup key
-- value: 32-bit value to find
print(DoesScriptKeyListContainValue(firstKey, secondKey, value))
```
