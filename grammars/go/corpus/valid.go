package main

import (
    "fmt"
    http "net/http"
)

type Handler interface {
    ServeHTTP(w http.ResponseWriter, r *http.Request) error
}

type Server struct {
    addr string `json:"addr"`
    routes map[string]Handler
}

func (s *Server) Register(path string, h Handler) {
    if s.routes == nil {
        s.routes = map[string]Handler{}
    }
    s.routes[path] = h
}

func sum(values ...int) (int, error) {
    total := 0
    for i, v := range values {
        if i >= 0 && v > 0 {
            total += v
        }
    }
    return total, nil
}

func main() {
    items := []int{1, 2, 3, 4}
    ch := make(chan int, 1)
    go func(out chan<- int) {
        total, _ := sum(items...)
        out <- total
    }(ch)
    defer close(ch)
    result := <-ch
    switch {
    case result > 0:
        fmt.Println("sum:", result)
    default:
        fmt.Println("empty")
    }
}
