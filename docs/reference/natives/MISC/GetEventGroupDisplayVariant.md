---
name: GetEventGroupDisplayVariant
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupDisplayVariant

Returns the effective display variant of the group, either overridden or computed.

```lua
GetEventGroupDisplayVariant(groupId: integer): integer
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

Returns the effective display variant of the group, either overridden or computed.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(GetEventGroupDisplayVariant(groupId))
```
