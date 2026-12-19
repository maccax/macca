---
name: GetEntityAttachedTo
kind: native
category: ENTITY
status: stable
confidence: strong
---

# GetEntityAttachedTo

Returns the attachment parent, or 0 if there is no resolved parent.

```lua
GetEntityAttachedTo(child: Entity): Entity
```

## Parameters

- `child` (Entity): Handle of the entity mounted on the parent.

## Returns

The attachment parent, or 0 if there is no resolved parent.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEntityAttachedTo(PlayerPedId()))
```

See also: IsEntityAttached
