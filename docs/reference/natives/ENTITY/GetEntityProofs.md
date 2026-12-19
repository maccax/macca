---
name: GetEntityProofs
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityProofs

Returns the current damage protection bitmask.

```lua
GetEntityProofs(entity: Entity): uint32
```

## Parameters

- `entity` (Entity): Current handle of the world entity to inspect or change.

## Returns

The current damage protection bitmask.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityProofs(PlayerPedId()))
```

See also: SetEntityProofs
