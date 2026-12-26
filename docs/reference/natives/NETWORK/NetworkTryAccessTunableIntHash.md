---
name: NetworkTryAccessTunableIntHash
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkTryAccessTunableIntHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads an integer tuning value from the local settings. A missing setting returns the supplied fallback.

```lua
NetworkTryAccessTunableIntHash(contextHash: Hash, settingHash: Hash, fallbackInt: integer): integer
```

## Parameters

- `contextHash` (Hash): Tuning context key. Combined with settingHash to select one entry.
- `settingHash` (Hash): Tuning key within the selected context.
- `fallbackInt` (integer): Integer returned when the setting is unavailable. Its unit belongs to the selected setting. Examples: 5000, 10000, 2000.

## Returns

Local integer setting, or fallbackInt.

## Notes

Client only.

See also: NetworkTryAccessTunableBoolHash
