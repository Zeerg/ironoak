import { BadRequestException } from '@nestjs/common';

export function objectValue(value: unknown, fields: readonly string[]): Record<string, unknown> {
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new BadRequestException('The request must be an object.');
  }
  const record = value as Record<string, unknown>;
  const unknownFields = Object.keys(record).filter((key) => !fields.includes(key));
  if (unknownFields.length > 0) {
    throw new BadRequestException(`Unknown fields: ${unknownFields.join(', ')}.`);
  }
  return record;
}

export function textValue(value: unknown, field: string, maximum: number, allowEmpty = false): string {
  if (typeof value !== 'string') {
    throw new BadRequestException(`${field} must be a string.`);
  }
  const text = value.trim();
  if ((!allowEmpty && text.length === 0) || text.length > maximum) {
    throw new BadRequestException(`${field} must contain ${allowEmpty ? 0 : 1}–${maximum} characters.`);
  }
  return text;
}

export function enumValue<T extends string>(value: unknown, field: string, choices: readonly T[]): T {
  if (typeof value !== 'string' || !choices.includes(value as T)) {
    throw new BadRequestException(`${field} must be one of: ${choices.join(', ')}.`);
  }
  return value as T;
}

export function taskId(value: string): number {
  const id = Number(value);
  if (!/^[1-9]\d*$/.test(value) || !Number.isSafeInteger(id)) {
    throw new BadRequestException('Task IDs must be positive safe integers.');
  }
  return id;
}
