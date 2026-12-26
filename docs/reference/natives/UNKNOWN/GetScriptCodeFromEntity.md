---
name: GetScriptCodeFromEntity
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# GetScriptCodeFromEntity

Looks up the code associated with the entity in the current context. Returns zero if no match is found.

```lua
GetScriptCodeFromEntity(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Existing world entity.

## Returns

The entity's code in the current context, or 0 if none matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptCodeFromEntity(PlayerPedId()))
```
