---
name: GetEventGroupIntByKey
kind: native
category: SCRIPT
status: stable
confidence: strong
---

# GetEventGroupIntByKey

Returns the signed integer for a key in the group definition. Zero can also mean no match.

```lua
GetEventGroupIntByKey(groupId: uint32, key: uint32): integer
```

## Parameters

- `groupId` (uint32): Event group identifier.
- `key` (uint32): Property key in the group definition.

## Returns

The signed integer for the group definition key, or 0 if unmatched.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupIntByKey(0, 0))
```
