---
name: console_playerHistory
kind: convar
set_with: set (server only)
default: 1
read_by: server
---

# console_playerHistory

Whether the web console keeps the history of the players, in `data/players.db`: the Macca identifier of each one, the last name they used, their first and last visit, their time on the server, and who warned, kicked, banned or let them back, when and why. Never their address. A player who has not come back for a year is erased, with their history, unless a ban still keeps them out. 0: nothing is kept, and the page only shows who is there. The bans themselves are in `data/bans.json`, whatever this says. Read when the program starts.

## Values

0 or 1

## Example

```cfg
set console_playerHistory 1
```
