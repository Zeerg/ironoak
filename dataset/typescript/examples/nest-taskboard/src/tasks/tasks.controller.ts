import { Body, Controller, Delete, Get, HttpCode, Param, Patch, Post, Query } from '@nestjs/common';
import { CreateTaskPipe, UpdateTaskPipe } from './task-body.pipes';
import { CreateTaskDto, TaskQueryDto, UpdateTaskDto } from './task.dto';
import type { Task } from './task.model';
import { taskId } from './task.validation';
import { TasksService } from './tasks.service';

@Controller('tasks')
export class TasksController {
  constructor(private readonly tasks: TasksService) {}

  @Post()
  create(@Body(CreateTaskPipe) input: CreateTaskDto): Task {
    return this.tasks.create(input);
  }

  @Get()
  list(@Query() query: unknown): { items: Task[]; total: number } {
    const items = this.tasks.list(TaskQueryDto.parse(query));
    return { items, total: items.length };
  }

  @Get(':id')
  get(@Param('id') id: string): Task {
    return this.tasks.get(taskId(id));
  }

  @Patch(':id')
  update(@Param('id') id: string, @Body(UpdateTaskPipe) input: UpdateTaskDto): Task {
    return this.tasks.update(taskId(id), input);
  }

  @Delete(':id')
  @HttpCode(204)
  delete(@Param('id') id: string): void {
    this.tasks.delete(taskId(id));
  }
}
