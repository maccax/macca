---
name: BgGetLaunchParamValue
kind: native
category: AUDIO
status: stable
confidence: strong
---

# BgGetLaunchParamValue

Reads an integer launch parameter or returns zero if missing or incompatible.

```lua
BgGetLaunchParamValue(scriptIndex: integer, paramKey: Hash): integer
```

## Parameters

- `scriptIndex` (integer): Background script index in the active list.
- `paramKey` (Hash): 32-bit launch key. Check it against a known key.

## Returns

Reads an integer launch parameter or returns zero if missing or incompatible.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BgGetLaunchParamValue(0, paramKey))
```
