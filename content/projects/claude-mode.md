+++
title = "claude-mode"
description = "A Claude Code sessions panel for Lem. Think htop, but for Claude sessions."
weight = 3

[extra]
repo = "https://github.com/sl33pii/claude-mode"
lang = "Common Lisp"
image = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/demo.gif"
thumb = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/overview.png"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/overview.png"
alt = "Session list with the detail of a working session"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/waiting.png"
alt = "A session waiting for a permission"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/all.png"
alt = "All sessions"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/claude-mode/HEAD/img/attach.png"
alt = "claude attach inside Lem"
+++

One screen inside Lem that lists every Claude Code session I have running, shows what
the one under the cursor is doing, and puts sessions that are waiting for an answer at
the top.

It is not a chat inside the editor: to talk to a session, the panel opens the normal
`claude` interface in a Lem terminal.
