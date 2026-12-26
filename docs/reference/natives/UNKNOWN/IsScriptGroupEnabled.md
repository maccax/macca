---
name: IsScriptGroupEnabled
kind: native
category: UNKNOWN
status: stable
confidence: strong
---

# IsScriptGroupEnabled

Reads the state set by SetScriptGroupEnabled. A missing group returns false.

```lua
IsScriptGroupEnabled(groupId: integer): boolean
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

True if the script group exists and is enabled.

## Notes

Client only. Called in game without error on 26/12/2026; what it does was read in the game, not tried on its own.

## Example

```lua
print(IsScriptGroupEnabled(0))
```
