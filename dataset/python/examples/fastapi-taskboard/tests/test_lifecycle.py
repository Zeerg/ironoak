"""Verify lifespan cleanup, independent apps, and dependency overrides."""

from fastapi.testclient import TestClient

from taskboard import create_app
from taskboard.dependencies import get_repository
from taskboard.models import ProjectCreate
from taskboard.repository import InMemoryRepository


def test_app_instances_are_isolated():
    first_app, second_app = create_app(), create_app()
    with TestClient(first_app) as first, TestClient(second_app) as second:
        assert first.post("/projects", json={"name": "First"}).json()["id"] == 1
        assert first.post("/projects/1/tasks", json={"title": "Only in first"}).status_code == 201
        assert second.get("/projects").json()["items"] == []
        assert second.get("/projects/1/tasks").status_code == 404
        assert second.post("/projects", json={"name": "Second"}).json()["id"] == 1
        assert second.get("/projects/1/tasks").json()["total"] == 0
        assert first.get("/projects/1").json()["name"] == "First"
        assert second.delete("/projects/1").status_code == 204
        assert first.get("/health").json()["tasks"] == 1


def test_lifespan_creates_and_closes_one_repository_each_time():
    repositories = []

    def factory():
        repository = InMemoryRepository()
        repositories.append(repository)
        return repository

    app = create_app(factory)
    for index in range(2):
        with TestClient(app) as client:
            assert len(repositories) == index + 1
            assert app.state.repository is repositories[-1]
            assert repositories[-1].closed is False
            assert client.get("/projects").json()["total"] == 0
            assert client.post("/projects", json={"name": "Temporary"}).json()["id"] == 1
        assert repositories[-1].closed is True
        assert app.state.repository is None
    assert repositories[0] is not repositories[1]


def test_dependency_override_uses_an_explicit_repository():
    alternate = InMemoryRepository()
    alternate.create_project(ProjectCreate(name="Injected"))
    app = create_app()
    app.dependency_overrides[get_repository] = lambda: alternate
    try:
        with TestClient(app) as client:
            assert client.get("/projects/1").json()["name"] == "Injected"
            assert app.state.repository.counts() == (0, 0)
            assert client.post("/projects", json={"name": "Also injected"}).json()["id"] == 2
    finally:
        app.dependency_overrides.clear()
        alternate.close()


def test_requests_without_lifespan_return_not_ready():
    client = TestClient(create_app())
    try:
        response = client.get("/health")
        assert response.status_code == 503
        assert response.json()["error"]["code"] == "not_ready"
    finally:
        client.close()
