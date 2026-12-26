---
name: GetScriptVolumeIdFromCode
kind: native
category: SCRIPT
status: stable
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

The matching volume ID in the current context, or 0 if none matches.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptVolumeIdFromCode(0))
```
