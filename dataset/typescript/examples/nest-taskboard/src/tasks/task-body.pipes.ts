import { Injectable } from '@nestjs/common';
import type { PipeTransform } from '@nestjs/common';
import { CreateTaskDto, UpdateTaskDto } from './task.dto';

@Injectable()
export class CreateTaskPipe implements PipeTransform<unknown, CreateTaskDto> {
  transform(value: unknown): CreateTaskDto {
    return CreateTaskDto.parse(value);
  }
}

@Injectable()
export class UpdateTaskPipe implements PipeTransform<unknown, UpdateTaskDto> {
  transform(value: unknown): UpdateTaskDto {
    return UpdateTaskDto.parse(value);
  }
}
