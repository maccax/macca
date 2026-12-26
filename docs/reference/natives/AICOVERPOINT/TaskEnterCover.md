---
name: TaskEnterCover
kind: native
category: AICOVERPOINT
status: experimental
confidence: probable
---

# TaskEnterCover

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Issues an instruction to enter cover using a packed cover-task description.

```lua
TaskEnterCover(coverRequest: bytes[128]): void
```

## Parameters

- `coverRequest` (bytes[128]): Packed 128-byte cover instruction with the actor, cover selection and position fields. Field meanings remain incomplete.

## Returns

No return value.

## Notes

The complete packed layout is not confirmed yet. No Lua construction example is available.
