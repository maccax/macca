---
name: SetScriptedConversationRoleVehicle
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetScriptedConversationRoleVehicle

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

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptedConversationRoleVehicle(conversation, role, GetVehiclePedIsUsing(PlayerPedId()))
```
