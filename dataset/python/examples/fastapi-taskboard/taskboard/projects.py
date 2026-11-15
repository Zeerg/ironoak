"""Expose project CRUD and bounded list responses."""

from typing import Annotated

from fastapi import APIRouter, Query, Response, status

from .dependencies import PositiveId, Repository
from .models import Page, Project, ProjectCreate, ProjectPatch

router = APIRouter(prefix="/projects", tags=["projects"])


@router.post("", response_model=Project, status_code=status.HTTP_201_CREATED)
def create_project(data: ProjectCreate, repository: Repository, response: Response) -> Project:
    project = repository.create_project(data)
    response.headers["Location"] = f"/projects/{project.id}"
    return project


@router.get("", response_model=Page[Project])
def list_projects(
    repository: Repository,
    archived: bool | None = None,
    q: Annotated[str, Query(max_length=120)] = "",
    offset: Annotated[int, Query(ge=0)] = 0,
    limit: Annotated[int, Query(ge=1, le=100)] = 20,
) -> Page[Project]:
    return repository.list_projects(archived=archived, q=q, offset=offset, limit=limit)


@router.get("/{project_id}", response_model=Project)
def get_project(project_id: PositiveId, repository: Repository) -> Project:
    return repository.get_project(project_id)


@router.patch("/{project_id}", response_model=Project)
def update_project(project_id: PositiveId, data: ProjectPatch, repository: Repository) -> Project:
    return repository.update_project(project_id, data)


@router.delete("/{project_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_project(
    project_id: PositiveId, repository: Repository, cascade: bool = False
) -> Response:
    repository.delete_project(project_id, cascade=cascade)
    return Response(status_code=status.HTTP_204_NO_CONTENT)
