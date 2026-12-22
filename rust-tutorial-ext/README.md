# Sphinx extension tutorial with a Rust core

A local proof of concept for writing Sphinx extensions with [PyO3](https://pyo3.rs/) and [maturin](https://www.maturin.rs/). It follows the [Hello World tutorial](https://github.com/sphinx-doc/sphinx/blob/v5.3.0/doc/development/tutorials/helloworld.rst) with its no-argument `.. helloworld::` directive, and the [Todo tutorial](https://github.com/sphinx-doc/sphinx/blob/v5.3.0/doc/development/tutorials/todo.rst) with `.. todo::`, `.. todolist::`, and `todo_include_todos` (off by default).

## Build and test

With Rust and uv installed, run the following from the project root. This example uses CPython 3.15 explicitly so uv does not select a different interpreter. CPython 3.10 also works.

```sh
uv venv --python 3.15
source .venv/bin/activate
uv pip install 'maturin>=1.8,<2'
maturin develop --extras test
sphinx-build -W -b html -D todo_include_todos=1 example_docs build/enabled
sphinx-build -W -b html -D todo_include_todos=0 example_docs build/disabled
pytest
```

## What goes where

- **Rust (`src/lib.rs`):** Greeting, todo ID and backlink formatting, and all mutations and ordering for the document-keyed todo store. The backlink description takes the translated template from Sphinx and applies its Python percent-formatting protocol through PyO3.
- **Python (`python/sphinx_rust_tutorial/`):** Sphinx registration and events, docutils subclasses, RST content parsing, translation lookup, and construction/rendering of doctree nodes and links. The builder supplies the relative URL; Rust adds the anchor.
- **Sphinx environment:** Rust manages the store through Python dictionaries, lists, and tuples rather than persisting a PyO3 class. The payload is a Python docutils node, so Sphinx can pickle the environment and merge parallel reader state without a custom serializer. The adapter copies todo nodes before storage and again for each summary insertion to keep the doctrees independent.

Use Python booleans in `conf.py` and `1`/`0` on the CLI: Sphinx 8.1 treats the nonempty `-D todo_include_todos=False` string as true.

Like the tutorial, this example does not track build dependencies from summary pages to other pages' todos. When editing a todo, use `sphinx-build -a` to rewrite existing summary pages without clearing the cached environment.
