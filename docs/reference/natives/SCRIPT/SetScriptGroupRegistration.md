---
name: SetScriptGroupRegistration
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptGroupRegistration

Registers or unregisters the group in the current context.

```lua
SetScriptGroupRegistration(groupId: uint32, registered: boolean): void
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `registered` (boolean): True to register, false to unregister.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
SetScriptGroupRegistration(groupId, true)
```
