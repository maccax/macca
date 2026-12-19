---
name: TryGetGroupDisplayCode
kind: native
category: HUD
status: stable
confidence: strong
---

# TryGetGroupDisplayCode

Looks up a group entry and copies its code to a one-byte output. Returns whether the entry exists.

```lua
TryGetGroupDisplayCode(entryId: integer): (boolean, uint32)
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.

## Returns

- `result` (boolean): result
- `displayCode` (uint32): displayCode

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local result, displayCode = TryGetGroupDisplayCode(0)
print(result, displayCode)
```
