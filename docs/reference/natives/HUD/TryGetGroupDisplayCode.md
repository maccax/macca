---
name: TryGetGroupDisplayCode
kind: native
category: HUD
status: stable
confidence: strong
---

# TryGetGroupDisplayCode

Looks up a group entry and returns its code.

```lua
TryGetGroupDisplayCode(entryId: integer): (boolean, uint32)
```

## Parameters

- `entryId` (integer): Identifier of the registry entry.

## Returns

- `found` (boolean): True when the game found it.
- `displayCode` (uint32): The code of the entry.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
local found, displayCode = TryGetGroupDisplayCode(0)
print(found, displayCode)
```
