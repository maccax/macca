---
name: ClearBlipName
kind: native
category: MAP
status: stable
confidence: verified
---

# ClearBlipName

Clears the custom blip name.

```lua
ClearBlipName(blip: integer): void
```

## Parameters

- `blip` (integer): Existing blip ID.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
ClearBlipName(0)
```
