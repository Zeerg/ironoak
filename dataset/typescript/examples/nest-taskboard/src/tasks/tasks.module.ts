import { Module } from '@nestjs/common';
import { CreateTaskPipe, UpdateTaskPipe } from './task-body.pipes';
import { TasksController } from './tasks.controller';
import { TasksService } from './tasks.service';

@Module({
  controllers: [TasksController],
  providers: [TasksService, CreateTaskPipe, UpdateTaskPipe],
})
export class TasksModule {}
