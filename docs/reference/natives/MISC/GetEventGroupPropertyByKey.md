---
name: GetEventGroupPropertyByKey
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupPropertyByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a numeric event group property, or zero if the key is missing.

```lua
GetEventGroupPropertyByKey(groupId: integer, propertyKey: Hash): uint32
```

## Parameters

- `groupId` (integer): Group identifier.
- `propertyKey` (Hash): Nonzero property key.

## Returns

Reads a numeric event group property, or zero if the key is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: group identifier
-- propertyKey: nonzero property key
print(GetEventGroupPropertyByKey(groupId, propertyKey))
```
