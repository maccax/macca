---
name: GetScriptEntityFromCode
kind: native
category: ENTITY
status: experimental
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

Experimental client call.
