package taskboard

import (
	"sort"
	"sync"
)

type repository struct {
	mu     sync.RWMutex
	nextID int64
	tasks  map[int64]Task
}

func newRepository() *repository {
	return &repository{nextID: 1, tasks: make(map[int64]Task)}
}

func (repo *repository) create(input TaskInput) Task {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	task := taskFromInput(repo.nextID, input)
	repo.nextID++
	repo.tasks[task.ID] = task
	return task
}

func (repo *repository) find(id int64) (Task, bool) {
	repo.mu.RLock()
	defer repo.mu.RUnlock()
	task, found := repo.tasks[id]
	return task, found
}

func (repo *repository) all() []Task {
	repo.mu.RLock()
	tasks := make([]Task, 0, len(repo.tasks))
	for _, task := range repo.tasks {
		tasks = append(tasks, task)
	}
	repo.mu.RUnlock()
	sort.Slice(tasks, func(i, j int) bool { return tasks[i].ID < tasks[j].ID })
	return tasks
}

func (repo *repository) replace(id int64, input TaskInput) (Task, bool) {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	if _, found := repo.tasks[id]; !found {
		return Task{}, false
	}
	task := taskFromInput(id, input)
	repo.tasks[id] = task
	return task, true
}

func (repo *repository) delete(id int64) bool {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	if _, found := repo.tasks[id]; !found {
		return false
	}
	delete(repo.tasks, id)
	return true
}

func taskFromInput(id int64, input TaskInput) Task {
	return Task{
		ID: id, Title: input.Title, Description: input.Description,
		Status: input.Status, Priority: input.Priority,
	}
}
