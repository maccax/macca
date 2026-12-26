---
name: SetScriptGroupRegistration
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# SetScriptGroupRegistration

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
