---
name: GetEventGroupDisplayVariant
kind: native
category: MISC
status: stable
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

The group's display variant after any override.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetEventGroupDisplayVariant(0))
```
