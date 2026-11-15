package bookstore

import "net/http"

// Book stores prices as integer cents, not floating-point amounts.
type Book struct {
	ID         int64  `json:"id"`
	Title      string `json:"title"`
	Author     string `json:"author"`
	Year       int    `json:"year"`
	PriceCents int    `json:"price_cents"`
	Stock      int    `json:"stock"`
}

// BookInput replaces all editable fields of a book.
type BookInput struct {
	Title      string `json:"title"`
	Author     string `json:"author"`
	Year       int    `json:"year"`
	PriceCents int    `json:"price_cents"`
	Stock      int    `json:"stock"`
}

type listQuery struct {
	Author  string
	Search  string
	InStock *bool
	Limit   int
	Offset  int
}

type bookResponse struct {
	Data Book `json:"data"`
}

type bookPage struct {
	Data   []Book `json:"data"`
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

func missingBookError() *appError {
	return &appError{status: http.StatusNotFound, Code: "book_not_found", Message: "book not found"}
}
