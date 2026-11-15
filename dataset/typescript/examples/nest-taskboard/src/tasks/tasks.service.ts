import { Injectable, NotFoundException } from '@nestjs/common';
import { CreateTaskDto, TaskQueryDto, UpdateTaskDto } from './task.dto';
import type { Task } from './task.model';

@Injectable()
export class TasksService {
  private readonly tasks = new Map<number, Task>();
  private nextId = 1;

  create(input: CreateTaskDto): Task {
    const task: Task = { id: this.nextId++, ...input, status: 'todo' };
    this.tasks.set(task.id, task);
    return { ...task };
  }

  list(query: TaskQueryDto): Task[] {
    return [...this.tasks.values()]
      .filter((task) => query.status === undefined || task.status === query.status)
      .filter((task) => query.priority === undefined || task.priority === query.priority)
      .filter((task) => `${task.title}\n${task.description}`.toLowerCase().includes(query.q))
      .sort((left, right) => left.id - right.id)
      .map((task) => ({ ...task }));
  }

  get(id: number): Task {
    const task = this.tasks.get(id);
    if (task === undefined) throw new NotFoundException(`Task ${id} was not found.`);
    return { ...task };
  }

  update(id: number, input: UpdateTaskDto): Task {
    const task = { ...this.get(id), ...input };
    this.tasks.set(id, task);
    return { ...task };
  }

  delete(id: number): void {
    this.get(id);
    this.tasks.delete(id);
  }
}
