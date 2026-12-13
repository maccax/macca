---
name: ReleaseScriptRecord
kind: native
category: SCRIPT
status: experimental
confidence: probable
---

# ReleaseScriptRecord

Looks up and processes a keyed entry in the script-record registry while holding its lock.

```lua
ReleaseScriptRecord(key: Hash): void
```

## Parameters

- `key` (Hash): Lookup key for the selected registry. Its accepted keys are unresolved.

## Returns

No return value.
