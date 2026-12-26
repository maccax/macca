---
name: GetScriptPerscharFromCode
kind: native
category: PERSCHAR
status: experimental
confidence: probable
---

# GetScriptPerscharFromCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the persistent character registered under this code in the current context. A missing entry gives a null reference.

```lua
GetScriptPerscharFromCode(lookupCode: integer): Entity
```

## Parameters

- `lookupCode` (integer): Code assigned to the entity in this context.

## Returns

Returns the persistent character registered under this code in the current context. A missing entry gives a null reference.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lookupCode: code assigned to the entity in this context
print(GetScriptPerscharFromCode(lookupCode))
```
