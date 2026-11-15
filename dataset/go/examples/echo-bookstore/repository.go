package bookstore

import (
	"sort"
	"sync"
)

type repository struct {
	mu     sync.RWMutex
	nextID int64
	books  map[int64]Book
}

func newRepository() *repository {
	return &repository{nextID: 1, books: make(map[int64]Book)}
}

func (repo *repository) create(input BookInput) Book {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	book := bookFromInput(repo.nextID, input)
	repo.nextID++
	repo.books[book.ID] = book
	return book
}

func (repo *repository) find(id int64) (Book, bool) {
	repo.mu.RLock()
	defer repo.mu.RUnlock()
	book, found := repo.books[id]
	return book, found
}

func (repo *repository) all() []Book {
	repo.mu.RLock()
	books := make([]Book, 0, len(repo.books))
	for _, book := range repo.books {
		books = append(books, book)
	}
	repo.mu.RUnlock()
	sort.Slice(books, func(i, j int) bool { return books[i].ID < books[j].ID })
	return books
}

func (repo *repository) replace(id int64, input BookInput) (Book, bool) {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	if _, found := repo.books[id]; !found {
		return Book{}, false
	}
	book := bookFromInput(id, input)
	repo.books[id] = book
	return book, true
}

func (repo *repository) delete(id int64) bool {
	repo.mu.Lock()
	defer repo.mu.Unlock()
	if _, found := repo.books[id]; !found {
		return false
	}
	delete(repo.books, id)
	return true
}

func bookFromInput(id int64, input BookInput) Book {
	return Book{
		ID: id, Title: input.Title, Author: input.Author, Year: input.Year,
		PriceCents: input.PriceCents, Stock: input.Stock,
	}
}
