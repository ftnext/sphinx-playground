from docutils import nodes
from sphinx.locale import _
from sphinx.util.docutils import SphinxDirective

from . import _core


class todo(nodes.Admonition, nodes.Element):
    pass


class todolist(nodes.General, nodes.Element):
    pass


def _store(env):
    if not hasattr(env, "rust_todo_store"):
        env.rust_todo_store = {}
    return env.rust_todo_store


class TodoDirective(SphinxDirective):
    has_content = True

    def run(self):
        anchor = _core.todo_id(self.env.new_serialno("todo"))
        target = nodes.target(ids=[anchor])
        entry = todo()
        entry += nodes.title(text=_("Todo"))
        entry += self.parse_content_to_nodes()
        _core.add(_store(self.env), self.env.docname, self.lineno, anchor, entry.deepcopy())
        return [target, entry]


class TodolistDirective(SphinxDirective):
    def run(self):
        return [todolist()]


def purge_todos(app, env, docname):
    _core.purge_doc(_store(env), docname)


def merge_todos(app, env, docnames, other):
    _core.merge_info(_store(env), tuple(docnames), _store(other))


def process_todo_nodes(app, doctree, fromdocname):
    if not app.config.todo_include_todos:
        for node in list(doctree.findall(todo)):
            node.parent.remove(node)
        for node in list(doctree.findall(todolist)):
            node.replace_self([])
        return

    entries = _core.list_entries(_store(app.env))
    for node in list(doctree.findall(todolist)):
        content = []
        for docname, line, anchor, entry in entries:
            uri = _core.source_uri(app.builder.get_relative_uri(fromdocname, docname), anchor)
            description = _core.source_description(
                _("(The original entry is located in %s, line %d and can be found "),
                str(app.env.doc2path(docname, base=False)),
                line,
            )
            reference = nodes.reference("", "", nodes.emphasis(text=_("here")), refuri=uri)
            backlink = nodes.paragraph("", "", nodes.Text(description), reference, nodes.Text(".)"))
            content.extend((entry.deepcopy(), backlink))
        node.replace_self(content)


def visit_todo_node(translator, node):
    translator.visit_admonition(node)


def depart_todo_node(translator, node):
    translator.depart_admonition(node)


def setup(app):
    app.add_config_value("todo_include_todos", False, "html")
    app.add_node(todolist)
    visitors = (visit_todo_node, depart_todo_node)
    app.add_node(todo, html=visitors, latex=visitors, text=visitors)
    app.add_directive("todo", TodoDirective)
    app.add_directive("todolist", TodolistDirective)
    app.connect("env-purge-doc", purge_todos)
    app.connect("env-merge-info", merge_todos)
    app.connect("doctree-resolved", process_todo_nodes)
    return {
        "version": "0.1",
        "env_version": 1,
        "parallel_read_safe": True,
        "parallel_write_safe": True,
    }
