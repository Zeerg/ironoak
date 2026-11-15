package bookstore

import (
	"fmt"
	"sync"
	"testing"
)

func TestRepositoryConcurrentOperations(t *testing.T) {
	repo := newRepository()
	const workers = 40
	var wait sync.WaitGroup
	failures := make(chan error, workers)
	for i := 0; i < workers; i++ {
		wait.Add(1)
		go func() {
			defer wait.Done()
			book := repo.create(BookInput{Title: "original", Author: "Author", Year: 2024, Stock: 1})
			updated, found := repo.replace(book.ID, BookInput{Title: "updated", Author: "Author", Year: 2025, Stock: 2})
			if !found || updated.ID != book.ID {
				failures <- fmt.Errorf("replace failed for id %d", book.ID)
				return
			}
			if stored, found := repo.find(book.ID); !found || stored.Title != "updated" {
				failures <- fmt.Errorf("find failed for id %d", book.ID)
				return
			}
			_ = repo.all()
			if book.ID%2 == 0 && !repo.delete(book.ID) {
				failures <- fmt.Errorf("delete failed for id %d", book.ID)
			}
		}()
	}
	wait.Wait()
	close(failures)
	for err := range failures {
		t.Error(err)
	}
	books := repo.all()
	if len(books) != workers/2 {
		t.Fatalf("count=%d want=%d", len(books), workers/2)
	}
	for index, book := range books {
		if book.ID != int64(index*2+1) || book.Title != "updated" {
			t.Fatalf("unexpected book at %d: %+v", index, book)
		}
	}
}

func TestRepositoryReturnsCopies(t *testing.T) {
	repo := newRepository()
	book := repo.create(BookInput{Title: "stored", Author: "Author", Year: 2024})
	book.Title = "changed"
	snapshot := repo.all()
	snapshot[0].Title = "also changed"
	stored, found := repo.find(book.ID)
	if !found || stored.Title != "stored" {
		t.Fatalf("caller changed repository state: %+v", stored)
	}
	if repo.delete(99) {
		t.Fatal("delete reported a missing book as found")
	}
}
