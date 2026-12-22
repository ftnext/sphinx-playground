use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList, PyString};

mod native;

type Todo = (usize, String, Py<PyAny>);
type Entry = (String, usize, String, Py<PyAny>);

#[pyfunction]
fn greeting() -> &'static str {
    "Hello World!"
}

#[pyfunction]
fn todo_id(serial: usize) -> String {
    format!("todo-{serial}")
}

#[pyfunction]
fn source_description(
    template: &Bound<'_, PyString>,
    filename: &str,
    line: usize,
) -> PyResult<String> {
    template
        .call_method1("__mod__", ((filename, line),))?
        .extract()
}

#[pyfunction]
fn source_uri(relative_uri: &str, anchor: &str) -> String {
    format!("{relative_uri}#{anchor}")
}

#[pyfunction]
fn add(
    store: &Bound<'_, PyDict>,
    docname: &str,
    line: usize,
    anchor: &str,
    node: Py<PyAny>,
) -> PyResult<()> {
    let todos = match store.get_item(docname)? {
        Some(value) => value.cast_into::<PyList>()?,
        None => {
            let todos = PyList::empty(store.py());
            store.set_item(docname, &todos)?;
            todos
        }
    };
    todos.append((line, anchor, node))
}

#[pyfunction]
fn purge_doc(store: &Bound<'_, PyDict>, docname: &str) -> PyResult<()> {
    if store.contains(docname)? {
        store.del_item(docname)?;
    }
    Ok(())
}

#[pyfunction]
fn merge_info(
    store: &Bound<'_, PyDict>,
    docnames: Vec<String>,
    other: &Bound<'_, PyDict>,
) -> PyResult<()> {
    for docname in docnames {
        if let Some(todos) = other.get_item(&docname)? {
            let todos = todos.cast_into::<PyList>()?;
            store.set_item(docname, todos.get_slice(0, todos.len()))?;
        } else {
            purge_doc(store, &docname)?;
        }
    }
    Ok(())
}

#[pyfunction]
fn list_entries(store: &Bound<'_, PyDict>) -> PyResult<Vec<Entry>> {
    let mut documents = store
        .iter()
        .map(|(name, todos)| Ok((name.extract::<String>()?, todos.extract::<Vec<Todo>>()?)))
        .collect::<PyResult<Vec<_>>>()?;
    documents.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
    Ok(documents
        .into_iter()
        .flat_map(|(docname, todos)| {
            todos
                .into_iter()
                .map(move |(line, anchor, node)| (docname.clone(), line, anchor, node))
        })
        .collect())
}

#[pymodule]
fn _core(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(greeting, module)?)?;
    module.add_function(wrap_pyfunction!(todo_id, module)?)?;
    module.add_function(wrap_pyfunction!(source_description, module)?)?;
    module.add_function(wrap_pyfunction!(source_uri, module)?)?;
    module.add_function(wrap_pyfunction!(add, module)?)?;
    module.add_function(wrap_pyfunction!(purge_doc, module)?)?;
    module.add_function(wrap_pyfunction!(merge_info, module)?)?;
    module.add_function(wrap_pyfunction!(list_entries, module)?)?;
    native::register(module)
}
