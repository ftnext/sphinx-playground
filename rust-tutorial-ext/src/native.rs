//! Sphinx can load the compiled module directly, without either Python adapter.

use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyDict, PyList, PyString, PyType};

use super::{
    add, greeting, list_entries, merge_info, purge_doc, source_description, source_uri, todo_id,
    Entry,
};

pub(super) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let nodes = py.import("docutils.nodes")?;
    let new_type = py.get_type::<PyType>();
    // Pickle looks up each class by module and name, even in a fresh interpreter.
    // Create these once at import, not once per Sphinx application.
    for (name, base) in [("todo", "Admonition"), ("todolist", "General")] {
        let bases = (nodes.getattr(base)?, nodes.getattr("Element")?);
        let attrs = [("__module__", module.name()?)].into_py_dict(py)?;
        module.add(name, new_type.call1((name, bases, attrs))?)?;
    }
    module.add_function(wrap_pyfunction!(setup, module)?)
}

fn add_directives(module: &Bound<'_, PyModule>, app: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = module.py();
    let directive = py
        .import("sphinx.util.docutils")?
        .getattr("SphinxDirective")?;
    let new_type = py.get_type::<PyType>();
    let partialmethod = py.import("functools")?.getattr("partialmethod")?;
    for (name, class_name, has_content, run) in [
        (
            "helloworld",
            "HelloWorld",
            false,
            wrap_pyfunction!(run_hello, module)?,
        ),
        (
            "todo",
            "TodoDirective",
            true,
            wrap_pyfunction!(run_todo, module)?,
        ),
        (
            "todolist",
            "TodolistDirective",
            false,
            wrap_pyfunction!(run_todolist, module)?,
        ),
    ] {
        let attrs = PyDict::new(py);
        attrs.set_item("__module__", module.name()?)?;
        attrs.set_item("has_content", has_content)?;
        // Built-in functions don't bind self when placed on a class.
        attrs.set_item("run", partialmethod.call1((run,))?)?;
        let class = new_type.call1((class_name, (&directive,), attrs))?;
        app.call_method1("add_directive", (name, class))?;
    }
    Ok(())
}

#[pyfunction(pass_module)]
fn setup<'py>(
    module: &Bound<'py, PyModule>,
    app: &Bound<'py, PyAny>,
) -> PyResult<Bound<'py, PyDict>> {
    let py = module.py();
    app.call_method1("add_config_value", ("todo_include_todos", false, "html"))?;
    app.call_method1("add_node", (module.getattr("todolist")?,))?;
    let visitors = (
        wrap_pyfunction!(visit_todo, module)?,
        wrap_pyfunction!(depart_todo, module)?,
    );
    let writers = ["html", "latex", "text"]
        .map(|name| (name, &visitors))
        .into_py_dict(py)?;
    app.call_method("add_node", (module.getattr("todo")?,), Some(&writers))?;
    add_directives(module, app)?;

    for (event, handler) in [
        ("env-purge-doc", wrap_pyfunction!(purge_todos, module)?),
        ("env-merge-info", wrap_pyfunction!(merge_todos, module)?),
        (
            "doctree-resolved",
            wrap_pyfunction!(process_todo_nodes, module)?,
        ),
    ] {
        app.call_method1("connect", (event, handler))?;
    }
    let metadata = PyDict::new(py);
    metadata.set_item("version", "0.1")?;
    metadata.set_item("env_version", 1)?;
    metadata.set_item("parallel_read_safe", true)?;
    metadata.set_item("parallel_write_safe", true)?;
    Ok(metadata)
}

fn store<'py>(env: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyDict>> {
    if !env.hasattr("rust_todo_store")? {
        env.setattr("rust_todo_store", PyDict::new(env.py()))?;
    }
    Ok(env.getattr("rust_todo_store")?.cast_into()?)
}

#[pyfunction]
fn run_hello<'py>(directive: &Bound<'py, PyAny>) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let nodes = directive.py().import("docutils.nodes")?;
    Ok(vec![nodes.call_method1("paragraph", ("", greeting()))?])
}

#[pyfunction(pass_module)]
fn run_todo<'py>(
    module: &Bound<'py, PyModule>,
    directive: &Bound<'py, PyAny>,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let py = module.py();
    let nodes = py.import("docutils.nodes")?;
    let env = directive.getattr("env")?;
    let anchor = todo_id(env.call_method1("new_serialno", ("todo",))?.extract()?);
    let ids = [("ids", vec![&anchor])].into_py_dict(py)?;
    let target = nodes.call_method("target", (), Some(&ids))?;
    let entry = module.getattr("todo")?.call0()?;
    let title = py.import("sphinx.locale")?.call_method1("_", ("Todo",))?;
    entry.call_method1("append", (nodes.call_method1("title", ("", title))?,))?;
    entry.call_method1(
        "extend",
        (directive.call_method0("parse_content_to_nodes")?,),
    )?;
    add(
        &store(&env)?,
        env.getattr("docname")?.extract()?,
        directive.getattr("lineno")?.extract()?,
        &anchor,
        entry.call_method0("deepcopy")?.unbind(),
    )?;
    Ok(vec![target, entry])
}

#[pyfunction(pass_module)]
fn run_todolist<'py>(
    module: &Bound<'py, PyModule>,
    _directive: &Bound<'py, PyAny>,
) -> PyResult<Vec<Bound<'py, PyAny>>> {
    Ok(vec![module.getattr("todolist")?.call0()?])
}

#[pyfunction]
fn purge_todos(_app: &Bound<'_, PyAny>, env: &Bound<'_, PyAny>, docname: &str) -> PyResult<()> {
    purge_doc(&store(env)?, docname)
}

#[pyfunction]
fn merge_todos(
    _app: &Bound<'_, PyAny>,
    env: &Bound<'_, PyAny>,
    docnames: &Bound<'_, PyAny>,
    other: &Bound<'_, PyAny>,
) -> PyResult<()> {
    // Sphinx passes a frozenset, not a sequence.
    let names = docnames
        .try_iter()?
        .map(|name| name?.extract::<String>())
        .collect::<PyResult<_>>()?;
    merge_info(&store(env)?, names, &store(other)?)
}

fn backlink<'py>(
    app: &Bound<'py, PyAny>,
    fromdocname: &str,
    (docname, line, anchor, _): &Entry,
) -> PyResult<Bound<'py, PyAny>> {
    let py = app.py();
    let nodes = py.import("docutils.nodes")?;
    let translate = py.import("sphinx.locale")?.getattr("_")?;
    let relative = app
        .getattr("builder")?
        .call_method1("get_relative_uri", (fromdocname, docname))?;
    let uri = source_uri(relative.extract()?, anchor);
    let filename = app
        .getattr("env")?
        .call_method1("doc2path", (docname, false))?
        .str()?;
    let template =
        translate.call1(("(The original entry is located in %s, line %d and can be found ",))?;
    let description = source_description(template.cast::<PyString>()?, filename.to_str()?, *line)?;
    let emphasis = nodes.call_method1("emphasis", ("", translate.call1(("here",))?))?;
    let attrs = [("refuri", uri)].into_py_dict(py)?;
    let reference = nodes.call_method("reference", ("", "", emphasis), Some(&attrs))?;
    let text = nodes.getattr("Text")?;
    nodes.call_method1(
        "paragraph",
        (
            "",
            "",
            text.call1((description,))?,
            reference,
            text.call1((".)",))?,
        ),
    )
}

#[pyfunction(pass_module)]
fn process_todo_nodes(
    module: &Bound<'_, PyModule>,
    app: &Bound<'_, PyAny>,
    doctree: &Bound<'_, PyAny>,
    fromdocname: &str,
) -> PyResult<()> {
    let py = app.py();
    // Snapshot each traversal before changing the tree.
    let find = |name: &str| {
        doctree
            .call_method1("findall", (module.getattr(name)?,))?
            .try_iter()?
            .collect::<PyResult<Vec<_>>>()
    };
    if !app
        .getattr("config")?
        .getattr("todo_include_todos")?
        .is_truthy()?
    {
        for node in find("todo")? {
            node.getattr("parent")?.call_method1("remove", (node,))?;
        }
        for node in find("todolist")? {
            node.call_method1("replace_self", (PyList::empty(py),))?;
        }
        return Ok(());
    }
    let lists = find("todolist")?;
    if lists.is_empty() {
        return Ok(());
    }
    let entries = list_entries(&store(&app.getattr("env")?)?)?;
    for node in lists {
        let content = PyList::empty(py);
        for entry @ (_, _, _, todo) in &entries {
            content.append(todo.bind(py).call_method0("deepcopy")?)?;
            content.append(backlink(app, fromdocname, entry)?)?;
        }
        node.call_method1("replace_self", (content,))?;
    }
    Ok(())
}

#[pyfunction]
fn visit_todo(translator: &Bound<'_, PyAny>, node: &Bound<'_, PyAny>) -> PyResult<()> {
    translator.call_method1("visit_admonition", (node,))?;
    Ok(())
}

#[pyfunction]
fn depart_todo(translator: &Bound<'_, PyAny>, node: &Bound<'_, PyAny>) -> PyResult<()> {
    translator.call_method1("depart_admonition", (node,))?;
    Ok(())
}
