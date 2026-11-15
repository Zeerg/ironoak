package bookstore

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

func (svc *service) create(input BookInput) (Book, error) {
	input, err := validateInput(input)
	if err != nil {
		return Book{}, err
	}
	return svc.repo.create(input), nil
}

func (svc *service) get(id int64) (Book, error) {
	book, found := svc.repo.find(id)
	if !found {
		return Book{}, missingBookError()
	}
	return book, nil
}

func (svc *service) replace(id int64, input BookInput) (Book, error) {
	input, err := validateInput(input)
	if err != nil {
		return Book{}, err
	}
	book, found := svc.repo.replace(id, input)
	if !found {
		return Book{}, missingBookError()
	}
	return book, nil
}

func (svc *service) delete(id int64) error {
	if !svc.repo.delete(id) {
		return missingBookError()
	}
	return nil
}

func (svc *service) list(query listQuery) (bookPage, error) {
	fields := make([]fieldError, 0)
	if query.Limit < 1 || query.Limit > 100 {
		fields = append(fields, fieldError{"limit", "must be between 1 and 100"})
	}
	if query.Offset < 0 {
		fields = append(fields, fieldError{"offset", "must be zero or greater"})
	}
	if len(fields) > 0 {
		return bookPage{}, validationError(fields)
	}
	author := strings.ToLower(strings.TrimSpace(query.Author))
	search := strings.ToLower(strings.TrimSpace(query.Search))
	filtered := make([]Book, 0)
	for _, book := range svc.repo.all() {
		if author != "" && !strings.Contains(strings.ToLower(book.Author), author) {
			continue
		}
		if search != "" && !strings.Contains(strings.ToLower(book.Title), search) {
			continue
		}
		if query.InStock != nil && (book.Stock > 0) != *query.InStock {
			continue
		}
		filtered = append(filtered, book)
	}
	start := min(query.Offset, len(filtered))
	end := start + min(query.Limit, len(filtered)-start)
	return bookPage{Data: filtered[start:end], Total: len(filtered), Limit: query.Limit, Offset: query.Offset}, nil
}

func validateInput(input BookInput) (BookInput, error) {
	input.Title = strings.TrimSpace(input.Title)
	input.Author = strings.TrimSpace(input.Author)
	fields := make([]fieldError, 0)
	if size := utf8.RuneCountInString(input.Title); size < 1 || size > 200 {
		fields = append(fields, fieldError{"title", "must contain between 1 and 200 characters"})
	}
	if size := utf8.RuneCountInString(input.Author); size < 1 || size > 120 {
		fields = append(fields, fieldError{"author", "must contain between 1 and 120 characters"})
	}
	if input.Year < 1450 || input.Year > 2100 {
		fields = append(fields, fieldError{"year", "must be between 1450 and 2100"})
	}
	if input.PriceCents < 0 || input.PriceCents > 10000000 {
		fields = append(fields, fieldError{"price_cents", "must be between 0 and 10000000"})
	}
	if input.Stock < 0 || input.Stock > 1000000 {
		fields = append(fields, fieldError{"stock", "must be between 0 and 1000000"})
	}
	if len(fields) > 0 {
		return BookInput{}, validationError(fields)
	}
	return input, nil
}
