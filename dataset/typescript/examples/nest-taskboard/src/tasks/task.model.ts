export const taskStatuses = ['todo', 'doing', 'done'] as const;
export const taskPriorities = ['low', 'normal', 'high'] as const;

export type TaskStatus = (typeof taskStatuses)[number];
export type TaskPriority = (typeof taskPriorities)[number];

export interface Task {
  readonly id: number;
  title: string;
  description: string;
  status: TaskStatus;
  priority: TaskPriority;
}
