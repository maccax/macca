---
name: IsEntityListedByAttachmentParent
kind: native
category: ENTITY
status: stable
confidence: strong
---

# IsEntityListedByAttachmentParent

Checks whether the entity appears in its attachment parent's list.

```lua
IsEntityListedByAttachmentParent(entity: Entity): boolean
```

## Parameters

- `entity` (Entity): Live entity handle.

## Returns

Checks whether the entity appears in its attachment parent's list.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsEntityListedByAttachmentParent(PlayerPedId()))
```
