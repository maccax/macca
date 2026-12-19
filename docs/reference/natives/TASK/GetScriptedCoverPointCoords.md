---
name: GetScriptedCoverPointCoords
kind: native
category: TASK
status: stable
confidence: strong
---

# GetScriptedCoverPointCoords

Returns the position of a registered cover point.

```lua
GetScriptedCoverPointCoords(coverId: integer): vector3
```

## Parameters

- `coverId` (integer): ID of an existing cover point.

## Returns

The position of a scripted cover point.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptedCoverPointCoords(0))
```
