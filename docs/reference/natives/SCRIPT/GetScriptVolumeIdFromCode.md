---
name: GetScriptVolumeIdFromCode
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# GetScriptVolumeIdFromCode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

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
