"""The vault of notes: what the project knows about the fly, from where, and where the code uses it.

`vault/README.md` in the repository says how the notes are laid out. This package reads them
(`notes`), checks that they hold together (`check`) and writes each subject's list of claims
(`build`). It reads Markdown and nothing else; Obsidian is not needed.
"""
