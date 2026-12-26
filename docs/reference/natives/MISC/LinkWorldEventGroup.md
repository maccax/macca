---
name: LinkWorldEventGroup
kind: native
category: MISC
status: stable
confidence: strong
---

# LinkWorldEventGroup

Records an association with a world event group when the two keys differ.

```lua
LinkWorldEventGroup(sourceKey: integer, groupId: integer): void
```

## Parameters

- `sourceKey` (integer): Key to associate.
- `groupId` (integer): Group identifier obtained for the event.

## Returns

No return value.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
LinkWorldEventGroup(0, 0)
```
