---
name: GetEventGroupIntByKey
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetEventGroupIntByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Returns the signed integer for a key in the group definition. Zero can also mean no match.

```lua
GetEventGroupIntByKey(groupId: uint32, key: uint32): integer
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `key` (uint32): Property key in the group definition.

## Returns

Returns the signed integer for a key in the group definition. Zero can also mean no match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- key: property key in the group definition
print(GetEventGroupIntByKey(groupId, key))
```
