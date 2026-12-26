---
name: SetScriptedConversationRoleVehicle
kind: native
category: AUDIO
status: experimental
confidence: strong
---

# SetScriptedConversationRoleVehicle

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Assigns a vehicle to an existing role in a scripted conversation. A missing role is ignored.

```lua
SetScriptedConversationRoleVehicle(conversation: Hash, role: Hash, vehicle: Vehicle): void
```

## Parameters

- `conversation` (Hash): Key of an existing scripted conversation.
- `role` (Hash): Hash of an existing role.
- `vehicle` (Vehicle): Existing vehicle.

## Returns

No return value.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
SetScriptedConversationRoleVehicle(conversation, role, vehicle)
```
