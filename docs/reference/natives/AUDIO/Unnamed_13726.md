---
name: Unnamed_13726
kind: native
category: AUDIO
status: experimental
confidence: guess
---

# Unnamed_13726

Builds a managed result for an audio request after checking service availability. Both switches together select an additional context check.

```lua
Unnamed_13726(requestCode: uint32, payload: int64, selector: integer, optionA: boolean, optionB: boolean): managed object
```

## Parameters

- `requestCode` (uint32): Code associated with the new request.
- `payload` (int64): Payload word for the request. Its interpretation is unresolved.
- `selector` (integer): Code selecting an entry, mode or field.
- `optionA` (boolean): First switch. Its gameplay effect is unresolved.
- `optionB` (boolean): Second switch. Its gameplay effect is unresolved.

## Returns

Managed reference supplied to the calling script.

## Notes

Experimental client call. The available Lua binding cannot express the full signature.

Nobody knows its real name yet: `Unnamed_13726` is a placeholder. An idea? Open an issue.
