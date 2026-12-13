---
name: SetVehicleConversationsPersist
kind: native
category: AUDIO
status: experimental
confidence: probable
---

# SetVehicleConversationsPersist

Sets persistence options for conversations in vehicles.

```lua
SetVehicleConversationsPersist(persist: boolean, filterA: boolean, filterB: boolean): void
```

## Parameters

- `persist` (boolean): Switch for preserving a vehicle conversation. The circumstances covered are unconfirmed.
- `filterA` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.
- `filterB` (boolean): Independent filtering switch at this position. Its selection rule is unconfirmed.

## Returns

No direct return value.

## Notes

Experimental signature. Parameter behavior still requires confirmation.

## Example

```lua
-- Experimental signature.
```
