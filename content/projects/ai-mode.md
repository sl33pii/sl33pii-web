+++
title = "ai-mode"
description = "One panel in Lem for Claude Code sessions, local models and Odysseus. Think htop, but for AI sessions."
weight = 3

[extra]
repo = "https://github.com/sl33pii/ai-mode"
lang = "Common Lisp"
image = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/demo.gif"
thumb = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/overview.png"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/overview.png"
alt = "A Claude Code session and a local chat in the same list"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/waiting.png"
alt = "A session waiting for a permission"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/models.png"
alt = "The local models found, with how each one is served"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/chat.png"
alt = "The chat with a local model"

[[extra.screenshots]]
src = "https://raw.githubusercontent.com/sl33pii/ai-mode/HEAD/img/attach.png"
alt = "claude attach inside Lem"
+++

One screen inside Lem that lists every AI session I have running, Claude Code or a model
on my own machine, shows what the one under the cursor is doing, and puts sessions that
are waiting for an answer at the top.

For local models it also starts and stops the server and opens a chat with the model.
It used to be called claude-mode and only knew about Claude Code.
