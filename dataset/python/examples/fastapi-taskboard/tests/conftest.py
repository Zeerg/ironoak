"""Provide a fixed clock, isolated app state, and sample request bodies."""

import json
from datetime import UTC, datetime
from pathlib import Path

import pytest
from fastapi.testclient import TestClient

from taskboard import create_app
from taskboard.repository import InMemoryRepository

FIXED_NOW = datetime(2025, 1, 2, 12, 0, tzinfo=UTC)


@pytest.fixture
def repository():
    return InMemoryRepository(clock=lambda: FIXED_NOW)


@pytest.fixture
def app(repository):
    return create_app(repository_factory=lambda: repository)


@pytest.fixture
def client(app):
    with TestClient(app) as test_client:
        yield test_client


@pytest.fixture
def sample_data():
    path = Path(__file__).resolve().parents[1] / "sample_data.json"
    return json.loads(path.read_text(encoding="utf-8"))


@pytest.fixture
def project(client, sample_data):
    response = client.post("/projects", json=sample_data["project"])
    assert response.status_code == 201
    return response.json()
