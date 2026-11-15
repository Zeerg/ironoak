package taskboard

import "net/http"

// Task is a stored task. Repository methods return value copies.
type Task struct {
	ID          int64  `json:"id"`
	Title       string `json:"title"`
	Description string `json:"description"`
	Status      string `json:"status"`
	Priority    int    `json:"priority"`
}

// TaskInput replaces all editable fields. An empty status means "todo".
type TaskInput struct {
	Title       string `json:"title"`
	Description string `json:"description"`
	Status      string `json:"status"`
	Priority    int    `json:"priority"`
}

type listQuery struct {
	Status string
	Search string
	Limit  int
	Offset int
}

type taskResponse struct {
	Data Task `json:"data"`
}

type taskPage struct {
	Data   []Task `json:"data"`
	Total  int    `json:"total"`
	Limit  int    `json:"limit"`
	Offset int    `json:"offset"`
}

type fieldError struct {
	Field   string `json:"field"`
	Message string `json:"message"`
}

type appError struct {
	status  int
	Code    string       `json:"code"`
	Message string       `json:"message"`
	Fields  []fieldError `json:"fields,omitempty"`
}

func (err *appError) Error() string {
	return err.Message
}

type errorResponse struct {
	Error *appError `json:"error"`
}

func validationError(fields []fieldError) *appError {
	return &appError{
		status:  http.StatusUnprocessableEntity,
		Code:    "validation_failed",
		Message: "request validation failed",
		Fields:  fields,
	}
}

func missingTaskError() *appError {
	return &appError{status: http.StatusNotFound, Code: "task_not_found", Message: "task not found"}
}
