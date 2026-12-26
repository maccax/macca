---
name: NetworkTryAccessTunableBoolHash
kind: native
category: NETWORK
status: experimental
confidence: verified
---

# NetworkTryAccessTunableBoolHash

> **Not open yet.** Macca knows this native, but a script cannot call it by its name: [how to try it](../../README.md#natives-to-find).

Reads a Boolean tuning value from the local settings. A missing setting returns the supplied fallback.

```lua
NetworkTryAccessTunableBoolHash(contextHash: Hash, settingHash: Hash, fallbackBool: boolean): boolean
```

## Parameters

- `contextHash` (Hash): Tuning context key. Combined with settingHash to select one entry.
- `settingHash` (Hash): Tuning key within the selected context.
- `fallbackBool` (boolean): Boolean returned when the tuning entry is missing.

## Returns

Local Boolean setting, or fallbackBool.

## Notes

Client only.

See also: NetworkTryAccessTunableIntHash
