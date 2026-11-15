"""Define validated input models and immutable repository records."""

from datetime import date, datetime
from enum import StrEnum
from typing import Annotated, Generic, Literal, Self, TypeVar

from pydantic import (
    BaseModel,
    ConfigDict,
    Field,
    StringConstraints,
    field_validator,
    model_validator,
)

Name = Annotated[str, StringConstraints(strip_whitespace=True, min_length=1, max_length=120)]
Description = Annotated[str, StringConstraints(strip_whitespace=True, max_length=2000)]
Priority = Annotated[int, Field(strict=True, ge=1, le=5)]


class TaskStatus(StrEnum):
    TODO = "todo"
    IN_PROGRESS = "in_progress"
    DONE = "done"


class InputModel(BaseModel):
    model_config = ConfigDict(extra="forbid")


class ProjectCreate(InputModel):
    name: Name
    description: Description = ""


class ProjectPatch(InputModel):
    name: Name | None = None
    description: Description | None = None
    archived: bool | None = Field(default=None, strict=True)

    @field_validator("name", "description", "archived")
    @classmethod
    def reject_null(cls, value):
        if value is None:
            raise ValueError("Field cannot be null.")
        return value

    @model_validator(mode="after")
    def require_change(self) -> Self:
        if not self.model_fields_set:
            raise ValueError("At least one field is required.")
        return self


class Project(ProjectCreate):
    model_config = ConfigDict(extra="forbid", frozen=True)
    id: int
    archived: bool = False
    created_at: datetime
    updated_at: datetime


class TaskCreate(InputModel):
    title: Name
    description: Description = ""
    status: TaskStatus = TaskStatus.TODO
    priority: Priority = 3
    due_date: date | None = None


class TaskPatch(InputModel):
    title: Name | None = None
    description: Description | None = None
    status: TaskStatus | None = None
    priority: Priority | None = None
    due_date: date | None = None

    @field_validator("title", "description", "status", "priority")
    @classmethod
    def reject_null(cls, value):
        if value is None:
            raise ValueError("Field cannot be null.")
        return value

    @model_validator(mode="after")
    def require_change(self) -> Self:
        if not self.model_fields_set:
            raise ValueError("At least one field is required.")
        return self


class Task(TaskCreate):
    model_config = ConfigDict(extra="forbid", frozen=True)
    id: int
    project_id: int
    created_at: datetime
    updated_at: datetime


Item = TypeVar("Item")


class Page(BaseModel, Generic[Item]):
    items: list[Item]
    total: int
    offset: int
    limit: int


class Health(BaseModel):
    status: Literal["ok"] = "ok"
    projects: int
    tasks: int
