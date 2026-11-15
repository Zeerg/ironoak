"""Resolve the repository from the current application, not a module global."""

from typing import Annotated

from fastapi import Depends, Path, Request

from .errors import DomainError
from .repository import InMemoryRepository


def get_repository(request: Request) -> InMemoryRepository:
    repository = request.app.state.repository
    if repository is None:
        raise DomainError(503, "not_ready", "The application lifespan is not active.")
    return repository


Repository = Annotated[InMemoryRepository, Depends(get_repository)]
PositiveId = Annotated[int, Path(gt=0)]
