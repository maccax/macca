---
name: GetPlayerFreeAimClosestBone
kind: native
category: PLAYER
status: experimental
confidence: strong
---

# GetPlayerFreeAimClosestBone

Looks up a bone hash for the nearby free aim target. Returns false if no key is available.

```lua
GetPlayerFreeAimClosestBone(player: uint32): (boolean, Hash)
```

## Parameters

- `player` (uint32): Local player index. Use 0. Only the low byte is read.

## Returns

- `result` (boolean): Looks up a bone hash for the nearby free aim target. Returns false if no key is available.
- `aimBoneOut` (Hash): Nonzero hash of the aimed bone. Output stays unchanged on failure.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
local found, bone = GetPlayerFreeAimClosestBone(PlayerId())
if found then print(bone) end
```
