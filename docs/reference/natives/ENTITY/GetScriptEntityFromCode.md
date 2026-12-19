---
name: GetScriptEntityFromCode
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetScriptEntityFromCode

Resolves a code to a world reference in the current script context. The result is used in character queries.

```lua
GetScriptEntityFromCode(lookupCode: uint32): Entity
```

## Parameters

- `lookupCode` (uint32): Key used in the lookup.

## Returns

World entity reference.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptEntityFromCode(0))
```
