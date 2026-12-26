---
name: GetScriptVehicleFromCode
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# GetScriptVehicleFromCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Looks up a registered vehicle by code in the current context.

```lua
GetScriptVehicleFromCode(lookupCode: integer): Entity
```

## Parameters

- `lookupCode` (integer): Code assigned to the entity in this context.

## Returns

Looks up a registered vehicle by code in the current context.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- lookupCode: code assigned to the entity in this context
print(GetScriptVehicleFromCode(lookupCode))
```
