package taskboard

import (
	"strings"
	"unicode/utf8"
)

type service struct {
	repo *repository
}

func newService(repo *repository) *service {
	return &service{repo: repo}
}

func (svc *service) create(input TaskInput) (Task, error) {
	input, err := validateInput(input)
	if err != nil {
		return Task{}, err
	}
	return svc.repo.create(input), nil
}

func (svc *service) get(id int64) (Task, error) {
	task, found := svc.repo.find(id)
	if !found {
		return Task{}, missingTaskError()
	}
	return task, nil
}

func (svc *service) replace(id int64, input TaskInput) (Task, error) {
	input, err := validateInput(input)
	if err != nil {
		return Task{}, err
	}
	task, found := svc.repo.replace(id, input)
	if !found {
		return Task{}, missingTaskError()
	}
	return task, nil
}

func (svc *service) delete(id int64) error {
	if !svc.repo.delete(id) {
		return missingTaskError()
	}
	return nil
}

func (svc *service) list(query listQuery) (taskPage, error) {
	fields := make([]fieldError, 0)
	if query.Status != "" && !validStatus(query.Status) {
		fields = append(fields, fieldError{"status", "must be todo, doing, or done"})
	}
	if query.Limit < 1 || query.Limit > 100 {
		fields = append(fields, fieldError{"limit", "must be between 1 and 100"})
	}
	if query.Offset < 0 {
		fields = append(fields, fieldError{"offset", "must be zero or greater"})
	}
	if len(fields) > 0 {
		return taskPage{}, validationError(fields)
	}
	search := strings.ToLower(strings.TrimSpace(query.Search))
	filtered := make([]Task, 0)
	for _, task := range svc.repo.all() {
		if query.Status != "" && task.Status != query.Status {
			continue
		}
		if search != "" && !strings.Contains(strings.ToLower(task.Title+" "+task.Description), search) {
			continue
		}
		filtered = append(filtered, task)
	}
	start := min(query.Offset, len(filtered))
	end := start + min(query.Limit, len(filtered)-start)
	return taskPage{Data: filtered[start:end], Total: len(filtered), Limit: query.Limit, Offset: query.Offset}, nil
}

func validateInput(input TaskInput) (TaskInput, error) {
	input.Title = strings.TrimSpace(input.Title)
	input.Description = strings.TrimSpace(input.Description)
	input.Status = strings.TrimSpace(input.Status)
	if input.Status == "" {
		input.Status = "todo"
	}
	fields := make([]fieldError, 0)
	if size := utf8.RuneCountInString(input.Title); size < 1 || size > 120 {
		fields = append(fields, fieldError{"title", "must contain between 1 and 120 characters"})
	}
	if utf8.RuneCountInString(input.Description) > 1000 {
		fields = append(fields, fieldError{"description", "must contain at most 1000 characters"})
	}
	if !validStatus(input.Status) {
		fields = append(fields, fieldError{"status", "must be todo, doing, or done"})
	}
	if input.Priority < 1 || input.Priority > 3 {
		fields = append(fields, fieldError{"priority", "must be between 1 and 3"})
	}
	if len(fields) > 0 {
		return TaskInput{}, validationError(fields)
	}
	return input, nil
}

func validStatus(status string) bool {
	return status == "todo" || status == "doing" || status == "done"
}
