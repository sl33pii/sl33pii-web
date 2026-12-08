+++
title = "lem-attach"
description = "Paste and drop images into Lem's terminal."
weight = 5

[extra]
repo = "https://github.com/sl33pii/lem-attach"
lang = "Common Lisp"
image = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/demo.gif"
thumb = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/paste.png"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/paste.png"
alt = "C-v with a screenshot in the clipboard"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/drop.png"
alt = "A file dropped on the Claude Code prompt"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/shell.png"
alt = "A file with a space in its name, dropped on a shell"
+++

The one thing I missed from a normal terminal emulator inside Lem was showing a program
a screenshot. With this, `C-v` in a terminal saves the image in the clipboard to a file
and pastes its path, and a file dragged onto a terminal window is pasted as a path
instead of being opened by Lem.

It is not tied to any program: the terminal gets the path, quoted if it needs it.
