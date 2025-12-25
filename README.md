# Beh-Beh Shell

A cross-platform shell built in Rust and capable of pushing its own commits. 

## Background

This started as a solution to the [CodeCrafters](https://app.codecrafters.io/) Build your own Shell project, which has been free this month (12/2025). I took it as an opportunity to build my Rust skills from virtually zero in a trial by fire and spent five feverish days working through the stages. Afterward, I refactored the code completely to learn more about structs, modules, crates, and tests, and implemented an input-handling system that CodeCrafters wouldn't allow<sup>1</sup>. This is now its own project, independent of (and, indeed, never tested against) that challenge. There's still a lot I can do to improve the use of Rust idiom and convention here, and I may add to it over time...

<sup>1</sup> <small>As far as I could tell, the CodeCrafters testing system doesn't actually use a terminal with a cursor—therefore, any calls to functions returning cursor position would hang indefinitely. This made it impossible to implement handling for e.g. left and right keypresses to move the cursor through the input.</small>

## Features

* **Fully-implemented** raw input handling (this was a bear...)
* **Builtins**: `pwd`, `cd`, `echo`, `type`, `history`, and `exit`
* **Executables** from `PATH`, so it can `git push` itself
* **Input parsing** with escapable characters (` `, `\`, `"`, `'`),  *single quotes* (contents read literally), and *double quotes* (contents can be escaped)
* `stdout` and `stderr` redirection to files via standard Unix syntax (`>`, `1>`, `>>`, `2>` etc.)
* **Command autocompletion**
* **Input history**
* **Command piping** with `|`

## Warnings

* *Not* a fully-implemented shell, does not have the complete [Bash feature set](https://www.gnu.org/software/bash/manual/bash.html)
* Does not currently handle certain errors, particularly file read/write errors, gracefully (todo...) and may crash
