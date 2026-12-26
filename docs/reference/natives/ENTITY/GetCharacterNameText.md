---
name: GetCharacterNameText
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetCharacterNameText

Builds managed text for the name associated with the entity.

```lua
GetCharacterNameText(entity: Entity, option: boolean = false): int64
```

## Parameters

- `entity` (Entity): Entity to resolve.
- `option` (boolean): Name lookup mode, precise effect unknown.

## Returns

64-bit result. Its meaning is not confirmed yet.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetCharacterNameText(PlayerPedId(), true))
```
