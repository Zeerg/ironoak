"""Expose tasks only through their parent project."""

from typing import Annotated

from fastapi import APIRouter, Query, Response, status

from .dependencies import PositiveId, Repository
from .models import Page, Task, TaskCreate, TaskPatch, TaskStatus

router = APIRouter(prefix="/projects/{project_id}/tasks", tags=["tasks"])


@router.post("", response_model=Task, status_code=status.HTTP_201_CREATED)
def create_task(
    project_id: PositiveId, data: TaskCreate, repository: Repository, response: Response
) -> Task:
    task = repository.create_task(project_id, data)
    response.headers["Location"] = f"/projects/{project_id}/tasks/{task.id}"
    return task


@router.get("", response_model=Page[Task])
def list_tasks(
    project_id: PositiveId,
    repository: Repository,
    status: TaskStatus | None = None,
    priority: Annotated[int | None, Query(ge=1, le=5)] = None,
    q: Annotated[str, Query(max_length=120)] = "",
    offset: Annotated[int, Query(ge=0)] = 0,
    limit: Annotated[int, Query(ge=1, le=100)] = 20,
) -> Page[Task]:
    return repository.list_tasks(
        project_id, status=status, priority=priority, q=q, offset=offset, limit=limit
    )


@router.get("/{task_id}", response_model=Task)
def get_task(project_id: PositiveId, task_id: PositiveId, repository: Repository) -> Task:
    return repository.get_task(project_id, task_id)


@router.patch("/{task_id}", response_model=Task)
def update_task(
    project_id: PositiveId, task_id: PositiveId, data: TaskPatch, repository: Repository
) -> Task:
    return repository.update_task(project_id, task_id, data)


@router.delete("/{task_id}", status_code=status.HTTP_204_NO_CONTENT)
def delete_task(project_id: PositiveId, task_id: PositiveId, repository: Repository) -> Response:
    repository.delete_task(project_id, task_id)
    return Response(status_code=status.HTTP_204_NO_CONTENT)
