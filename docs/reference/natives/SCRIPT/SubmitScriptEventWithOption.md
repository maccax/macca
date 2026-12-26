---
name: SubmitScriptEventWithOption
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# SubmitScriptEventWithOption

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a typed group 4 event with a script-context option.

```lua
SubmitScriptEventWithOption(payload: input buffer, typeInfo: event type descriptor, submitOption: integer): void
```

## Parameters

- `payload` (input buffer): Data laid out according to the supplied event type.
- `typeInfo` (event type descriptor): Type descriptor supplying the public type code and the payload size.
- `submitOption` (integer): Zero selects an additional current-script lookup. Its purpose is not known yet.

## Returns

No return value.

See also: SubmitScriptEvent
