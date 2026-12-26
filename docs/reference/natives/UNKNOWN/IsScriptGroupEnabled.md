---
name: IsScriptGroupEnabled
kind: native
category: UNKNOWN
status: experimental
confidence: strong
---

# IsScriptGroupEnabled

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads the state set by SetScriptGroupEnabled. A missing group returns false.

```lua
IsScriptGroupEnabled(groupId: integer): boolean
```

## Parameters

- `groupId` (integer): Event group identifier.

## Returns

Reads the state set by SetScriptGroupEnabled. A missing group returns false.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
-- groupId: event group identifier
print(IsScriptGroupEnabled(groupId))
```
