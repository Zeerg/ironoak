"""Return JSON errors and preserve native HTTP error headers."""

from flask import Flask, jsonify
from werkzeug.exceptions import HTTPException


class APIError(Exception):
    def __init__(self, status: int, code: str, message: str, *, details: dict | None = None):
        super().__init__(message)
        self.status = status
        self.code = code
        self.message = message
        self.details = details


def register_error_handlers(app: Flask) -> None:
    @app.errorhandler(APIError)
    def api_error(error: APIError):
        body = {"code": error.code, "message": error.message}
        if error.details is not None:
            body["details"] = error.details
        return jsonify(error=body), error.status

    @app.errorhandler(HTTPException)
    def http_error(error: HTTPException):
        response = error.get_response()
        response.set_data(app.json.dumps({
            "error": {
                "code": error.name.lower().replace(" ", "_"),
                "message": error.description,
            }
        }))
        response.content_type = "application/json"
        return response
