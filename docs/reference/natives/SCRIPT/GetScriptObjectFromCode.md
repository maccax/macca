---
name: GetScriptObjectFromCode
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetScriptObjectFromCode

Looks up the entity associated with an object key in the current context.

```lua
GetScriptObjectFromCode(key: Hash): Entity
```

## Parameters

- `key` (Hash): Lookup key for the selected registry. Its accepted keys are not known yet.

## Returns

A structured 16-byte result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptObjectFromCode(key))
```
