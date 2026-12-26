---
name: GetEventGroupUnsignedValueByKey
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetEventGroupUnsignedValueByKey

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the unsigned value for a group key or zero if it is missing.

```lua
GetEventGroupUnsignedValueByKey(groupId: uint32, key: uint32): uint32
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `key` (uint32): Property key in the group definition.

## Returns

Reads the unsigned value for a group key or zero if it is missing.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
-- key: property key in the group definition
print(GetEventGroupUnsignedValueByKey(groupId, key))
```
