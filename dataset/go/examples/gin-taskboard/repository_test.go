package taskboard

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
			task := repo.create(TaskInput{Title: "original", Status: "todo", Priority: 1})
			updated, found := repo.replace(task.ID, TaskInput{Title: "updated", Status: "done", Priority: 2})
			if !found || updated.ID != task.ID {
				failures <- fmt.Errorf("replace failed for id %d", task.ID)
				return
			}
			if stored, found := repo.find(task.ID); !found || stored.Title != "updated" {
				failures <- fmt.Errorf("find failed for id %d", task.ID)
				return
			}
			_ = repo.all()
			if task.ID%2 == 0 && !repo.delete(task.ID) {
				failures <- fmt.Errorf("delete failed for id %d", task.ID)
			}
		}()
	}
	wait.Wait()
	close(failures)
	for err := range failures {
		t.Error(err)
	}
	tasks := repo.all()
	if len(tasks) != workers/2 {
		t.Fatalf("count=%d want=%d", len(tasks), workers/2)
	}
	for index, task := range tasks {
		if task.ID != int64(index*2+1) || task.Title != "updated" {
			t.Fatalf("unexpected task at %d: %+v", index, task)
		}
	}
}

func TestRepositoryReturnsCopies(t *testing.T) {
	repo := newRepository()
	task := repo.create(TaskInput{Title: "stored", Status: "todo", Priority: 1})
	task.Title = "changed"
	snapshot := repo.all()
	snapshot[0].Title = "also changed"
	stored, found := repo.find(task.ID)
	if !found || stored.Title != "stored" {
		t.Fatalf("caller changed repository state: %+v", stored)
	}
	if repo.delete(99) {
		t.Fatal("delete reported a missing task as found")
	}
}
