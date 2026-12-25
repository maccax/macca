---
name: GetLinkedEventGroupId
kind: native
category: CAMERA
status: experimental
confidence: strong
---

# GetLinkedEventGroupId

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
