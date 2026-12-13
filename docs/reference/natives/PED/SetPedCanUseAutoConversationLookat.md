---
name: SetPedCanUseAutoConversationLookat
kind: native
category: PED
status: experimental
confidence: verified
---

# SetPedCanUseAutoConversationLookat

Controls whether the ped can turn to look during automatic conversations.

```lua
SetPedCanUseAutoConversationLookat(ped: Ped, enabled: boolean): void
```

## Parameters

- `ped` (Ped): Ped being examined or modified. Use a live ped handle.
- `enabled` (boolean): true enables the named behaviour or flag. false clears it. Observed values include false, true.

## Returns

No return value.

## Notes

Client only.

See also: PlayFacialAnim, ClearFacialIdleAnimOverride
