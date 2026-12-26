---
name: SetVehicleConversationsPersist
kind: native
category: AUDIO
status: stable
confidence: strong
---

# SetVehicleConversationsPersist

Sets persistence options for conversations in vehicles.

```lua
SetVehicleConversationsPersist(persist: boolean, filterA: boolean, filterB: boolean): void
```

## Parameters

- `persist` (boolean): Switch for preserving a vehicle conversation. The circumstances covered are not confirmed yet.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is not confirmed yet.

## Returns

No return value.

## Notes

Client only. Parameter behavior still requires confirmation. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetVehicleConversationsPersist(true, true, true)
```
