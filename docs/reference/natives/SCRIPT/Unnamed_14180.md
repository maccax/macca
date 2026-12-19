---
name: Unnamed_14180
kind: native
category: SCRIPT
status: experimental
confidence: strong
---

# Unnamed_14180

Temporarily switches the thread context to handle a request and restores the previous values.

```lua
Unnamed_14180(entryId: integer, option: boolean): boolean
```

## Parameters

- `entryId` (integer): ID processed under the temporary context.
- `option` (boolean): Processing option on the current thread.

## Returns

Boolean. Updates thread-local script state using an identifier and a switch, and returns a condition.

## Notes

Experimental client call.

See also: SubmitScriptEvent

Nobody knows its real name yet: `Unnamed_14180` is a placeholder. An idea? Open an issue.
