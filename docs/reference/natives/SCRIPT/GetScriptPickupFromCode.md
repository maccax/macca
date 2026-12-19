---
name: GetScriptPickupFromCode
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# GetScriptPickupFromCode

Looks up a pickup by code in the current context.

```lua
GetScriptPickupFromCode(pickupCode: integer): Entity
```

## Parameters

- `pickupCode` (integer): Code of the pickup to look up.

## Returns

A structured 16-byte result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptPickupFromCode(0))
```
