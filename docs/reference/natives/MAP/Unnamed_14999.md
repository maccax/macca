---
name: Unnamed_14999
kind: native
category: MAP
status: experimental
confidence: guess
---

# Unnamed_14999

Processes a blip slot and a second keyed value. The first slot is cleared on the successful release path.

```lua
Unnamed_14999(blipSlot: input/output buffer, secondValue: input buffer): void
```

## Parameters

- `blipSlot` (input/output buffer): Writable blip slot. The release routine can overwrite it with zero.
- `secondValue` (input buffer): Readable 32-bit value forwarded on the script-owned dispatch path.

## Returns

No return value.

## Notes

Wait for a verified binding before invoking it.

Nobody knows its real name yet: `Unnamed_14999` is a placeholder. An idea? Open an issue.
