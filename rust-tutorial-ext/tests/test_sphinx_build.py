import shutil
import subprocess
import sys
from pathlib import Path

import pytest

EXAMPLE_DOCS = Path(__file__).resolve().parents[1] / "example_docs"


def build_html(source, output, *flags):
    return subprocess.run(
        [sys.executable, "-m", "sphinx", "-W", "-b", "html", *flags, str(source), str(output)],
        capture_output=True,
        text=True,
    )


def assert_success(result):
    assert result.returncode == 0, result.stdout + result.stderr


@pytest.mark.parametrize("enabled", [True, False])
def test_example_with_todos_enabled_or_disabled(tmp_path, enabled):
    flags = ("-D", f"todo_include_todos={int(enabled)}")
    assert_success(build_html(EXAMPLE_DOCS, tmp_path, *flags))

    index = (tmp_path / "index.html").read_text()
    getting_started = (tmp_path / "getting-started.html").read_text()
    release = (tmp_path / "guides" / "release.html").read_text()
    assert "<p>Hello World!</p>" in index
    assert ('id="todo-0"' in getting_started) == enabled
    assert ('id="todo-0"' in release) == enabled
    assert ("<strong>installation steps</strong>" in getting_started) == enabled
    assert ("Add an example release checklist." in release) == enabled
    assert ('href="getting-started.html#todo-0"' in index) == enabled
    assert ('href="guides/release.html#todo-0"' in index) == enabled
    assert index.count('class="admonition-title">Todo</p>') == (2 if enabled else 0)


def test_empty_todolist(tmp_path):
    source = tmp_path / "src"
    source.mkdir()
    shutil.copy(EXAMPLE_DOCS / "conf.py", source)
    (source / "index.rst").write_text("Empty list\n==========\n\n.. todolist::\n")

    output = tmp_path / "html"
    assert_success(build_html(source, output, "-D", "todo_include_todos=1"))
    index = (output / "index.html").read_text()
    assert "Empty list" in index
    assert 'class="admonition-title"' not in index
    assert "The original entry" not in index


@pytest.mark.skipif(sys.platform == "win32", reason="Sphinx parallel reading requires fork")
def test_parallel_merge_and_cached_environment_purge(tmp_path):
    source = tmp_path / "src"
    shutil.copytree(EXAMPLE_DOCS, source)
    output = tmp_path / "html"
    visibility = ("-D", "todo_include_todos=1")

    assert_success(build_html(source, output, "-j", "2", *visibility))
    index = (output / "index.html").read_text()
    assert 'href="getting-started.html#todo-0"' in index
    assert 'href="guides/release.html#todo-0"' in index

    (source / "getting-started.rst").write_text("Getting started\n===============\n\nNo todos.\n")
    result = build_html(source, output, "-a", *visibility)
    assert_success(result)
    assert "loading pickled environment... done" in result.stdout
    index = (output / "index.html").read_text()
    assert "installation steps" not in index
    assert 'href="getting-started.html#todo-0"' not in index
    assert 'href="guides/release.html#todo-0"' in index


def test_helloworld_rejects_unexpected_content(tmp_path):
    source = tmp_path / "src"
    source.mkdir()
    shutil.copy(EXAMPLE_DOCS / "conf.py", source)
    (source / "index.rst").write_text("Bad directive\n=============\n\n.. helloworld:: someone\n")

    result = build_html(source, tmp_path / "html")
    assert result.returncode != 0
    assert 'Error in "helloworld" directive' in result.stderr
    assert "no content permitted" in result.stderr
