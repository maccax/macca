---
name: TryGetVolumeEntryBool
kind: native
category: STREAMING
status: experimental
confidence: verified
---

# TryGetVolumeEntryBool

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a boolean volume property and reports success.

```lua
TryGetVolumeEntryBool(volumeId: integer, entryKey: Hash): (boolean, boolean)
```

## Parameters

- `volumeId` (integer): Existing volume ID.
- `entryKey` (Hash): Volume property hash.

## Returns

- `result` (boolean): True when the entry was read.
- `result` (boolean): Receives the boolean on success.

## Notes

Client only. Read in the game, not tried yet.

## Example

```lua
TryGetVolumeEntryBool(volumeId, entryKey)
```
