---
name: LinkWorldEventGroup
kind: native
category: MISC
status: experimental
confidence: strong
---

# LinkWorldEventGroup

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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

Client only. Read in the game, not tried yet.

## Example

```lua
-- sourceKey: key to associate
-- groupId: group identifier obtained for the event
LinkWorldEventGroup(sourceKey, groupId)
```
