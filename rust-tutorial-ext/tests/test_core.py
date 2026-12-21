import pickle

import pytest
from docutils import nodes

from sphinx_rust_tutorial import _core
from sphinx_rust_tutorial.todo import todo


def test_greeting_and_source_description():
    assert _core.greeting() == "Hello World!"
    assert _core.todo_id(3) == "todo-3"
    assert _core.source_uri("guides/release.html", "todo-3") == "guides/release.html#todo-3"
    assert _core.source_uri("", "todo-3") == "#todo-3"
    assert _core.source_description("%s, line %d", "guides/release.rst", 7) == (
        "guides/release.rst, line 7"
    )


def test_store_order_and_pickle_roundtrip():
    store = {}
    _core.add(store, "z", 4, "todo-0", todo("", nodes.paragraph(text="First")))
    _core.add(store, "a", 2, "todo-0", todo("", nodes.paragraph(text="Second")))
    _core.add(store, "a", 6, "todo-1", todo("", nodes.paragraph(text="Third")))

    entries = _core.list_entries(pickle.loads(pickle.dumps(store)))
    assert [entry[:3] for entry in entries] == [
        ("a", 2, "todo-0"),
        ("a", 6, "todo-1"),
        ("z", 4, "todo-0"),
    ]
    assert all(isinstance(node, todo) for _, _, _, node in entries)
    assert [node.astext() for _, _, _, node in entries] == ["Second", "Third", "First"]


def test_merge_replaces_only_worker_docs_and_purge_removes_entries():
    store = {}
    _core.add(store, "keep", 2, "todo-0", "untouched")
    _core.add(store, "updated", 2, "todo-0", "old")
    _core.add(store, "emptied", 2, "todo-0", "removed")
    worker = {}
    _core.add(worker, "updated", 3, "todo-0", "new")
    _core.add(worker, "keep", 3, "todo-0", "ignore worker's stale copy")
    _core.merge_info(store, ["updated", "emptied"], worker)
    _core.add(worker, "updated", 5, "todo-1", "not in the merged snapshot")
    assert _core.list_entries(store) == [
        ("keep", 2, "todo-0", "untouched"),
        ("updated", 3, "todo-0", "new"),
    ]

    _core.purge_doc(store, "updated")
    assert _core.list_entries(store) == [("keep", 2, "todo-0", "untouched")]


def test_empty_store():
    store = {}
    _core.purge_doc(store, "missing")
    _core.merge_info(store, ["missing"], {})
    assert _core.list_entries(store) == []


def test_invalid_core_input_raises_python_errors():
    with pytest.raises(TypeError):
        _core.add({"guide": None}, "guide", 1, "todo-0", None)
    with pytest.raises(ValueError, match="expected tuple of length 3"):
        _core.list_entries({"guide": [(1,)]})
    with pytest.raises(TypeError):
        _core.source_description("%s", "guide.rst", 1)
