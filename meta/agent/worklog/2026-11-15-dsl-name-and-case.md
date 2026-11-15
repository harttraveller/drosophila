# 2026-11-15: the language's name, and one rule for case

Asked by the user after reading `meta/agent/docs/dsl-proposal.md`: name it NQL or DQL, whichever is free, and put the code blocks in one case form (snake case and Pascal case, as in Python).

- **Name: DQL, the Drosophila Query Language.** Both sets of letters are in use elsewhere (web search, same day). NQL clashes on the full name "Neural Query Language"; DQL only on the letters. The reasoning is in section 11 of the proposal.
- **Case**, stated in section 3: snake case for keywords, functions and every declared name; Pascal case for constructors (decoders, the forms of a thing); dataset spellings and unit symbols unchanged.
- **Changes to the syntax that the rule for case brought with it:**
  - Declared names are words, not strings: `arm walking_sugar`, `experiment sugar_at_the_proboscis`.
  - Arms made from a list are `arm image_motion(g) for g in {...}`, named `image_motion(0.03)`; the string with `{g}` in it is gone.
  - A thing's form is `form Sphere(radius: 4 mm)`.
- **One fix found on the way:** `malecns-v1.0` is not a word under the lexical rules, so the dataset's name is now a string.
- Only the proposal was edited. No code, nothing run.
