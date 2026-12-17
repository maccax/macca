---
name: scripting_minifyClientScripts
kind: convar
set_with: set (server only)
default: 0
read_by: server
---

# scripting_minifyClientScripts

Client scripts are lightened before they are sent to players: comments removed, lines kept (error lines stay right).

## Values

0 or 1

## Example

```cfg
set scripting_minifyClientScripts 0
```
