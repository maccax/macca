---
name: GetScriptVolumeIdFromCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptVolumeIdFromCode

Looks up a volume ID by code in the current context. Returns zero if there is no match.

```lua
GetScriptVolumeIdFromCode(volumeCode: uint32): integer
```

## Parameters

- `volumeCode` (uint32): Volume code defined in the current context.

## Returns

Looks up a volume ID by code in the current context. Returns zero if there is no match.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- volumeCode: volume code defined in the current context
print(GetScriptVolumeIdFromCode(volumeCode))
```
