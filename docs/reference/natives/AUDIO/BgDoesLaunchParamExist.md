---
name: BgDoesLaunchParamExist
kind: native
category: AUDIO
status: stable
confidence: strong
---

# BgDoesLaunchParamExist

Checks whether a background script has a launch parameter.

```lua
BgDoesLaunchParamExist(scriptIndex: integer, paramKey: Hash): boolean
```

## Parameters

- `scriptIndex` (integer): Background script index in the active list.
- `paramKey` (Hash): 32-bit launch key. Check it against a known key.

## Returns

Checks whether a background script has a launch parameter.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(BgDoesLaunchParamExist(0, paramKey))
```
