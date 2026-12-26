---
name: RequestSavegameOperationByMode
kind: native
category: MISC
status: experimental
confidence: strong
---

# RequestSavegameOperationByMode

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Submits a mode and selector to the save-game operation manager and reports acceptance. The complete mode list is not known yet.

```lua
RequestSavegameOperationByMode(mode: integer, selector: integer): boolean
```

## Parameters

- `mode` (integer): Selects the processing mode. Signed 32-bit input. Which values are valid is not known yet.
- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Which values are valid is not known yet.

## Returns

Boolean result of the test.
