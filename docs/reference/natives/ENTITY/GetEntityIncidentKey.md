---
name: GetEntityIncidentKey
kind: native
category: ENTITY
status: experimental
confidence: strong
---

# GetEntityIncidentKey

Returns the entity incident key, or zero if the component is missing.

```lua
GetEntityIncidentKey(entity: Entity): integer
```

## Parameters

- `entity` (Entity): Entity to use.

## Returns

Returns the entity incident key, or zero if the component is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
print(GetEntityIncidentKey(PlayerPedId()))
```
