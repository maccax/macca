---
name: GetEntityIncidentKey
kind: native
category: ENTITY
status: stable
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

The entity's incident key, or 0 if the component is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityIncidentKey(PlayerPedId()))
```
