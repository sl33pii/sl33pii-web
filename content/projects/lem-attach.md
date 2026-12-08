+++
title = "lem-attach"
description = "Paste and drop images into Lem's terminal."
weight = 5

[extra]
repo = "https://github.com/sl33pii/lem-attach"
lang = "Common Lisp"
image = "https://raw.githubusercontent.com/sl33pii/lem-attach/HEAD/img/demo.gif"
+++

The one thing I missed from a normal terminal emulator inside Lem was showing a program
a screenshot. With this, `C-v` in a terminal saves the image in the clipboard to a file
and pastes its path, and a file dragged onto a terminal window is pasted as a path
instead of being opened by Lem.

It is not tied to any program: the terminal gets the path, quoted if it needs it.
