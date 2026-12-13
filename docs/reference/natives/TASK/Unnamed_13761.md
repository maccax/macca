---
name: Unnamed_13761
kind: native
category: TASK
status: experimental
confidence: probable
---

# Unnamed_13761

Builds a task from caller-owned data and reports whether it was submitted.

```lua
Unnamed_13761(pedRef: bytes[16], taskData: pointer): boolean
```

## Parameters

- `pedRef` (bytes[16]): Packed record. The field layout is unconfirmed.
- `taskData` (pointer): Caller-owned storage with the required layout and lifetime.

## Returns

True when the documented test succeeds, otherwise false.

## Notes

A typed binding with caller-owned storage is required.

Nobody knows its real name yet: `Unnamed_13761` is a placeholder. An idea? Open an issue.
