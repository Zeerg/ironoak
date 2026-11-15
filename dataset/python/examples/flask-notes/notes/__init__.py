"""Build independent Flask apps with explicit local storage."""

from collections.abc import Mapping

from flask import Flask

from .api import blueprint
from .errors import register_error_handlers
from .storage import NoteStore


def create_app(
    config: Mapping[str, object] | None = None, *, store: NoteStore | None = None
) -> Flask:
    app = Flask(__name__, static_folder=None)
    app.config.from_mapping(MAX_CONTENT_LENGTH=16 * 1024)
    if config is not None:
        app.config.update(config)
    app.json.sort_keys = False
    app.extensions["note_store"] = store if store is not None else NoteStore()
    app.register_blueprint(blueprint)
    register_error_handlers(app)
    return app
