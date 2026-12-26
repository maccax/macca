---
name: SetScriptGroupRegistration
kind: native
category: SCRIPT
status: stable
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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptGroupRegistration(0, true)
```
