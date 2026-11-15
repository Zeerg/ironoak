"""Keep records isolated and make compound operations atomic."""

from collections.abc import Callable
from datetime import UTC, datetime
from threading import RLock

from .errors import DomainError
from .models import Page, Project, ProjectCreate, ProjectPatch, Task, TaskCreate, TaskPatch, TaskStatus


def utc_now() -> datetime:
    return datetime.now(UTC)


class InMemoryRepository:
    def __init__(self, clock: Callable[[], datetime] = utc_now):
        self._clock = clock
        self._lock = RLock()
        self._projects: dict[int, Project] = {}
        self._tasks: dict[int, Task] = {}
        self._next_project_id = 1
        self._next_task_id = 1
        self.closed = False

    def close(self) -> None:
        with self._lock:
            self._projects.clear()
            self._tasks.clear()
            self.closed = True

    def _ensure_open(self) -> None:
        if self.closed:
            raise DomainError(503, "repository_closed", "The repository is closed.")

    def _project(self, project_id: int) -> Project:
        self._ensure_open()
        project = self._projects.get(project_id)
        if project is None:
            raise DomainError(404, "project_not_found", "The project does not exist.")
        return project

    def _task(self, project_id: int, task_id: int) -> Task:
        self._project(project_id)
        task = self._tasks.get(task_id)
        if task is None or task.project_id != project_id:
            raise DomainError(404, "task_not_found", "The task does not exist in this project.")
        return task

    def _unique_name(self, name: str, except_id: int | None = None) -> None:
        if any(
            project.name.casefold() == name.casefold() and project.id != except_id
            for project in self._projects.values()
        ):
            raise DomainError(409, "duplicate_project", "A project already has this name.")

    def counts(self) -> tuple[int, int]:
        with self._lock:
            self._ensure_open()
            return len(self._projects), len(self._tasks)

    def create_project(self, data: ProjectCreate) -> Project:
        with self._lock:
            self._ensure_open()
            self._unique_name(data.name)
            now = self._clock()
            project = Project(
                **data.model_dump(), id=self._next_project_id, created_at=now, updated_at=now
            )
            self._projects[project.id] = project
            self._next_project_id += 1
            return project

    def get_project(self, project_id: int) -> Project:
        with self._lock:
            return self._project(project_id)

    def list_projects(
        self, *, archived: bool | None, q: str, offset: int, limit: int
    ) -> Page[Project]:
        with self._lock:
            self._ensure_open()
            needle = q.strip().casefold()
            matches = [
                project
                for project in sorted(self._projects.values(), key=lambda item: item.id)
                if (archived is None or project.archived == archived)
                and needle in f"{project.name} {project.description}".casefold()
            ]
            return Page[Project](
                items=matches[offset : offset + limit], total=len(matches), offset=offset, limit=limit
            )

    def update_project(self, project_id: int, data: ProjectPatch) -> Project:
        with self._lock:
            project = self._project(project_id)
            changes = data.model_dump(exclude_unset=True)
            if "name" in changes:
                self._unique_name(changes["name"], except_id=project_id)
            updated = project.model_copy(update={**changes, "updated_at": self._clock()})
            self._projects[project_id] = updated
            return updated

    def delete_project(self, project_id: int, *, cascade: bool) -> None:
        with self._lock:
            self._project(project_id)
            children = [task_id for task_id, task in self._tasks.items() if task.project_id == project_id]
            if children and not cascade:
                raise DomainError(409, "project_not_empty", "Delete tasks first or use cascade=true.")
            for task_id in children:
                del self._tasks[task_id]
            del self._projects[project_id]

    def create_task(self, project_id: int, data: TaskCreate) -> Task:
        with self._lock:
            project = self._project(project_id)
            if project.archived:
                raise DomainError(409, "project_archived", "An archived project cannot accept new tasks.")
            now = self._clock()
            task = Task(
                **data.model_dump(),
                id=self._next_task_id,
                project_id=project_id,
                created_at=now,
                updated_at=now,
            )
            self._tasks[task.id] = task
            self._next_task_id += 1
            return task

    def get_task(self, project_id: int, task_id: int) -> Task:
        with self._lock:
            return self._task(project_id, task_id)

    def list_tasks(
        self,
        project_id: int,
        *,
        status: TaskStatus | None,
        priority: int | None,
        q: str,
        offset: int,
        limit: int,
    ) -> Page[Task]:
        with self._lock:
            self._project(project_id)
            needle = q.strip().casefold()
            matches = [
                task
                for task in sorted(self._tasks.values(), key=lambda item: item.id)
                if task.project_id == project_id
                and (status is None or task.status == status)
                and (priority is None or task.priority == priority)
                and needle in f"{task.title} {task.description}".casefold()
            ]
            return Page[Task](
                items=matches[offset : offset + limit], total=len(matches), offset=offset, limit=limit
            )

    def update_task(self, project_id: int, task_id: int, data: TaskPatch) -> Task:
        with self._lock:
            task = self._task(project_id, task_id)
            changes = data.model_dump(exclude_unset=True)
            updated = task.model_copy(update={**changes, "updated_at": self._clock()})
            self._tasks[task_id] = updated
            return updated

    def delete_task(self, project_id: int, task_id: int) -> None:
        with self._lock:
            self._task(project_id, task_id)
            del self._tasks[task_id]
