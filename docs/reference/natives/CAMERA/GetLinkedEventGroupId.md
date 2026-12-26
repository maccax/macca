---
name: GetLinkedEventGroupId
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# GetLinkedEventGroupId

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the linked group identifier or zero if there is no link.

```lua
GetLinkedEventGroupId(groupId: integer): uint32
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

Returns the linked group identifier or zero if there is no link.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(GetLinkedEventGroupId(groupId))
```
