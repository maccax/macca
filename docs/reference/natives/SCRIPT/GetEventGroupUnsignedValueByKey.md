---
name: GetEventGroupUnsignedValueByKey
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetEventGroupUnsignedValueByKey

Reads the unsigned value for a group key or zero if it is missing.

```lua
GetEventGroupUnsignedValueByKey(groupId: uint32, key: uint32): uint32
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `key` (uint32): Property key in the group definition.

## Returns

The group key's unsigned value, or 0 if the key is missing.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupUnsignedValueByKey(0, 0))
```
