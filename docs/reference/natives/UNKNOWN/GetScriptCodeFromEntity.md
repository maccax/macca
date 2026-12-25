---
name: GetScriptCodeFromEntity
kind: native
category: UNKNOWN
status: experimental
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

Looks up the code associated with the entity in the current context. Returns zero if no match is found.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetScriptCodeFromEntity(PlayerPedId()))
```
