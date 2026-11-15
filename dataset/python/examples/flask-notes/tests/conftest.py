"""Provide isolated native clients and deterministic note timestamps."""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest

from notes import create_app
from notes.storage import NoteStore

FIXED_NOW = datetime(2025, 1, 2, 12, 0, tzinfo=UTC)


@pytest.fixture
def store():
    return NoteStore(clock=lambda: FIXED_NOW)


@pytest.fixture
def app(store):
    return create_app({"TESTING": True}, store=store)


@pytest.fixture
def client(app):
    with app.test_client() as test_client:
        yield test_client


@pytest.fixture
def sample_data():
    path = Path(__file__).resolve().parents[1] / "sample_data.json"
    return json.loads(path.read_text(encoding="utf-8"))


@pytest.fixture
def note(client, sample_data):
    response = client.post("/notes", json=sample_data["notes"][0])
    assert response.status_code == 201
    return response.get_json()
