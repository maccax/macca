---
name: SetScriptWantedStateRequest
kind: native
category: LAW
status: stable
confidence: strong
---

# SetScriptWantedStateRequest

Adds or removes the current context's request in the entity's wanted manager. The effect on pursuits is not confirmed yet.

```lua
SetScriptWantedStateRequest(entity: Entity, enabled: boolean): void
```

## Parameters

- `entity` (Entity): Entity with a wanted manager, typically the player ped.
- `enabled` (boolean): True adds the request, false removes it.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
SetScriptWantedStateRequest(PlayerPedId(), true)
```
