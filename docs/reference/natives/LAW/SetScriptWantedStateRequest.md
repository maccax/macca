---
name: SetScriptWantedStateRequest
kind: native
category: LAW
status: experimental
confidence: strong
---

# SetScriptWantedStateRequest

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
SetScriptWantedStateRequest(PlayerPedId(), true)
```
