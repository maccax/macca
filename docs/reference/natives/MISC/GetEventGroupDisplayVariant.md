---
name: GetEventGroupDisplayVariant
kind: native
category: MISC
status: experimental
confidence: strong
---

# GetEventGroupDisplayVariant

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
