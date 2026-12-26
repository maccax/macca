---
name: GetScriptPropFromCode
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetScriptPropFromCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a registered prop by code in the current context.

```lua
GetScriptPropFromCode(lookupCode: Hash): Entity
```

## Parameters

- `lookupCode` (Hash): Code assigned to the entity in this context.

## Returns

Looks up a registered prop by code in the current context.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lookupCode: code assigned to the entity in this context
print(GetScriptPropFromCode(lookupCode))
```
