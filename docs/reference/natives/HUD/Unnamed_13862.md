---
name: Unnamed_13862
kind: native
category: HUD
status: experimental
confidence: guess
---

# Unnamed_13862

Searches the selected GPS route slot for an entry. A match allows the route record to be copied into the supplied output.

```lua
Unnamed_13862(selector: integer, entry: input buffer, output: output buffer): boolean
```

## Parameters

- `selector` (integer): Selects a member or operation within the current context. Signed 32-bit input. Its valid application range is unresolved. Observed values (1).
- `entry` (input buffer): Readable script-owned storage. A matching buffer binding is required.
- `output` (output buffer): Writable script-owned storage. A matching output binding is required.

## Returns

Boolean result of the test.

## Notes

Wait for a verified binding before invoking it.

See also: Unnamed_13828

Nobody knows its real name yet: `Unnamed_13862` is a placeholder. An idea? Open an issue.
