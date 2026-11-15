import { BadRequestException } from '@nestjs/common';
import { taskPriorities, taskStatuses } from './task.model';
import type { TaskPriority, TaskStatus } from './task.model';
import { enumValue, objectValue, textValue } from './task.validation';

export class CreateTaskDto {
  constructor(
    readonly title: string,
    readonly description: string,
    readonly priority: TaskPriority,
  ) {}

  static parse(value: unknown): CreateTaskDto {
    const body = objectValue(value, ['title', 'description', 'priority']);
    return new CreateTaskDto(
      textValue(body.title, 'title', 120),
      body.description === undefined ? '' : textValue(body.description, 'description', 1000, true),
      body.priority === undefined ? 'normal' : enumValue(body.priority, 'priority', taskPriorities),
    );
  }
}

export class UpdateTaskDto {
  title?: string;
  description?: string;
  status?: TaskStatus;
  priority?: TaskPriority;

  static parse(value: unknown): UpdateTaskDto {
    const body = objectValue(value, ['title', 'description', 'status', 'priority']);
    if (Object.keys(body).length === 0) {
      throw new BadRequestException('An update must contain at least one field.');
    }
    const update = new UpdateTaskDto();
    if (body.title !== undefined) update.title = textValue(body.title, 'title', 120);
    if (body.description !== undefined) update.description = textValue(body.description, 'description', 1000, true);
    if (body.status !== undefined) update.status = enumValue(body.status, 'status', taskStatuses);
    if (body.priority !== undefined) update.priority = enumValue(body.priority, 'priority', taskPriorities);
    return update;
  }
}

export class TaskQueryDto {
  constructor(
    readonly q: string,
    readonly status?: TaskStatus,
    readonly priority?: TaskPriority,
  ) {}

  static parse(value: unknown): TaskQueryDto {
    const query = objectValue(value, ['q', 'status', 'priority']);
    return new TaskQueryDto(
      query.q === undefined ? '' : textValue(query.q, 'q', 120, true).toLowerCase(),
      query.status === undefined ? undefined : enumValue(query.status, 'status', taskStatuses),
      query.priority === undefined ? undefined : enumValue(query.priority, 'priority', taskPriorities),
    );
  }
}
