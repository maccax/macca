---
name: GetEventGroupType
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupType

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the event group category code. A missing definition returns zero.

```lua
GetEventGroupType(groupId: integer): uint32
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

Reads the event group category code. A missing definition returns zero.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(GetEventGroupType(groupId))
```
