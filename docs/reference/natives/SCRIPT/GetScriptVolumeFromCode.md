---
name: GetScriptVolumeFromCode
kind: native
category: SCRIPT
status: stable
confidence: verified
---

# GetScriptVolumeFromCode

Looks up a volume by code in the current thread and returns its identifier.

```lua
GetScriptVolumeFromCode(volumeCode: integer): integer
```

## Parameters

- `volumeCode` (integer): Volume code in the current context.

## Returns

Signed 32-bit integer. Updates thread-local script context during processing of a selected record and returns a signed result.

## Notes

Client only. Called in game without error on 19/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(GetScriptVolumeFromCode(0))
```

See also: GetIdOfThisThread
