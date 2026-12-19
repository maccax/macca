---
name: CreateGuardZoneForEntity
kind: native
category: LAW
status: stable
confidence: strong
---

# CreateGuardZoneForEntity

Looks up a guard-zone definition and attempts to instantiate it for the specified entity.

```lua
CreateGuardZoneForEntity(guardZoneHash: Hash, entity: Entity): boolean
```

## Parameters

- `guardZoneHash` (Hash): Registered guard-zone definition to look up.
- `entity` (Entity): World entity being inspected or acted on. Use a current entity handle.

## Returns

True on successful zone creation, provisionally.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(CreateGuardZoneForEntity(guardZoneHash, PlayerPedId()))
```
