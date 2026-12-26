---
name: GetScriptKeyListFromCode
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptKeyListFromCode

Returns a reference to a list of keys associated with the code in the current context.

```lua
GetScriptKeyListFromCode(key: Hash): int64
```

## Parameters

- `key` (Hash): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

A value of type int64.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptKeyListFromCode(key))
```
