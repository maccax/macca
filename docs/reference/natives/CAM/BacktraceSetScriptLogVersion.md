---
name: BacktraceSetScriptLogVersion
kind: native
category: CAM
status: stable
confidence: verified
---

# BacktraceSetScriptLogVersion

Sets the version number used in script diagnostics.

```lua
BacktraceSetScriptLogVersion(version: integer): void
```

## Parameters

- `version` (integer): Integer version number.

## Returns

No return value.

## Notes

Client only. Called in game without error on 21/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
BacktraceSetScriptLogVersion(0)
```
