---
name: RequestSavegameOperationByMode
kind: native
category: MISC
status: experimental
confidence: strong
---

# RequestSavegameOperationByMode

Submits a mode and selector to the save-game operation manager and reports acceptance. The complete mode list is unresolved.

```lua
RequestSavegameOperationByMode(mode: integer, selector: integer): boolean
```

## Parameters

- `mode` (integer): Selects the processing mode. Signed 32-bit input. Its valid application range is unresolved.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved.

## Returns

Boolean result of the test.
