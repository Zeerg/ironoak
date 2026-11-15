"""Build an ASGI application with one repository per lifespan."""

from collections.abc import Callable
from contextlib import asynccontextmanager

from fastapi import FastAPI

from . import projects, tasks
from .dependencies import Repository
from .errors import DomainError, domain_error_handler
from .models import Health
from .repository import InMemoryRepository


def create_app(
    repository_factory: Callable[[], InMemoryRepository] = InMemoryRepository,
) -> FastAPI:
    @asynccontextmanager
    async def lifespan(app: FastAPI):
        repository = repository_factory()
        app.state.repository = repository
        try:
            yield
        finally:
            app.state.repository = None
            repository.close()

    app = FastAPI(
        title="Taskboard",
        version="1.0.0",
        lifespan=lifespan,
        docs_url=None,
        redoc_url=None,
    )
    app.state.repository = None
    app.add_exception_handler(DomainError, domain_error_handler)
    app.include_router(projects.router)
    app.include_router(tasks.router)

    @app.get("/health", response_model=Health, tags=["health"])
    def health(repository: Repository) -> Health:
        project_count, task_count = repository.counts()
        return Health(projects=project_count, tasks=task_count)

    return app
