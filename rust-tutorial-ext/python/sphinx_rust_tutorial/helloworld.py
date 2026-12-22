from docutils import nodes
from sphinx.util.docutils import SphinxDirective

from . import _core


class HelloWorld(SphinxDirective):
    def run(self):
        return [nodes.paragraph(text=_core.greeting())]


def setup(app):
    app.add_directive("helloworld", HelloWorld)
    return {"version": "0.1", "parallel_read_safe": True, "parallel_write_safe": True}
