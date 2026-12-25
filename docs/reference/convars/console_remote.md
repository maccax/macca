---
name: console_remote
kind: convar
set_with: set (server only)
default: 0
read_by: server
---

# console_remote

Opens the web console to people who are not on the machine: the port of `console_port`, in UDP, encrypted with the key of the server. They enter with the Console button of their launcher, if they have the right `console` in `permissions.cfg` (`add_ace group.admin console allow`); each command also needs its own right, `command.<name>`, and stopping or restarting the server needs `command.quit`. A password is possible, never needed: `console_password` in `secrets.cfg`. Read when the program starts.

## Values

0 or 1

## Example

```cfg
set console_remote 0
```
