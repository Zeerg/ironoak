package bookstore

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"strings"
	"testing"

	"github.com/labstack/echo/v4"
)

func TestBookLifecycle(t *testing.T) {
	app := New()
	created := request(app, "POST", "/api/books", `{"title":"  The Go Book  ","author":"  Ada Writer  ","year":2024,"price_cents":2599,"stock":4}`)
	if created.Code != http.StatusCreated || created.Header().Get("Location") != "/api/books/1" {
		t.Fatalf("create: status=%d headers=%v body=%s", created.Code, created.Header(), created.Body)
	}
	book := readBook(t, created)
	if book.ID != 1 || book.Title != "The Go Book" || book.Author != "Ada Writer" || book.PriceCents != 2599 || book.Stock != 4 {
		t.Fatalf("unexpected created book: %+v", book)
	}
	got := request(app, "GET", "/api/books/1", "")
	if got.Code != http.StatusOK || readBook(t, got) != book {
		t.Fatalf("get: status=%d body=%s", got.Code, got.Body)
	}
	expectError(t, request(app, "PUT", "/api/books/1", `{"title":"Invalid replacement","author":"Author","year":1400}`), 422, "validation_failed")
	if readBook(t, request(app, "GET", "/api/books/1", "")) != book {
		t.Fatal("invalid update changed the stored book")
	}
	second := request(app, "POST", "/api/books", `{"title":"Other Stories","author":"Grace Reader","year":2020,"price_cents":1499,"stock":0}`)
	if second.Code != http.StatusCreated {
		t.Fatalf("second create: %d %s", second.Code, second.Body)
	}
	updated := request(app, "PUT", "/api/books/1", `{"title":"The Go Book, revised","author":"Ada Writer","year":2025,"price_cents":2799,"stock":2}`)
	if updated.Code != http.StatusOK || readBook(t, updated).PriceCents != 2799 || readBook(t, updated).Year != 2025 {
		t.Fatalf("update: status=%d body=%s", updated.Code, updated.Body)
	}
	page := readPage(t, request(app, "GET", "/api/books?author=ADA&q=GO&in_stock=true&limit=1", ""))
	if page.Total != 1 || page.Limit != 1 || page.Offset != 0 || len(page.Data) != 1 || page.Data[0].ID != 1 {
		t.Fatalf("filtered page: %+v", page)
	}
	page = readPage(t, request(app, "GET", "/api/books?in_stock=false", ""))
	if page.Total != 1 || len(page.Data) != 1 || page.Data[0].ID != 2 {
		t.Fatalf("out-of-stock page: %+v", page)
	}
	page = readPage(t, request(app, "GET", "/api/books?limit=1&offset=1", ""))
	if page.Total != 2 || len(page.Data) != 1 || page.Data[0].ID != 2 {
		t.Fatalf("second page: %+v", page)
	}
	deleted := request(app, "DELETE", "/api/books/1", "")
	if deleted.Code != http.StatusNoContent || deleted.Body.Len() != 0 {
		t.Fatalf("delete: status=%d body=%s", deleted.Code, deleted.Body)
	}
	expectError(t, request(app, "GET", "/api/books/1", ""), 404, "book_not_found")
	expectError(t, request(app, "DELETE", "/api/books/1", ""), 404, "book_not_found")
	page = readPage(t, request(app, "GET", "/api/books?offset=100", ""))
	if page.Total != 1 || len(page.Data) != 0 || page.Data == nil {
		t.Fatalf("empty page must use an array: %+v", page)
	}
}

func TestValidationAndStableErrors(t *testing.T) {
	app := New()
	problem := expectError(t, request(app, "POST", "/api/books", `{"title":" ","author":" ","year":1400,"price_cents":-1,"stock":-1}`), 422, "validation_failed")
	wantFields := []fieldError{
		{"title", "must contain between 1 and 200 characters"},
		{"author", "must contain between 1 and 120 characters"},
		{"year", "must be between 1450 and 2100"},
		{"price_cents", "must be between 0 and 10000000"},
		{"stock", "must be between 0 and 1000000"},
	}
	if !reflect.DeepEqual(problem.Fields, wantFields) {
		t.Fatalf("validation fields: got=%+v want=%+v", problem.Fields, wantFields)
	}
	cases := []struct {
		name   string
		method string
		path   string
		body   string
		status int
		code   string
	}{
		{"malformed", "POST", "/api/books", `{"title":`, 400, "invalid_json"},
		{"unknown field", "POST", "/api/books", `{"title":"Book","extra":true}`, 400, "invalid_json"},
		{"null", "POST", "/api/books", `null`, 400, "invalid_json"},
		{"empty object", "POST", "/api/books", `{}`, 422, "validation_failed"},
		{"array", "POST", "/api/books", `[]`, 400, "invalid_json"},
		{"wrong field type", "POST", "/api/books", `{"title":42}`, 400, "invalid_json"},
		{"fractional price", "POST", "/api/books", `{"price_cents":1.5}`, 400, "invalid_json"},
		{"long title", "POST", "/api/books", `{"title":"` + strings.Repeat("a", 201) + `","author":"Author","year":2024}`, 422, "validation_failed"},
		{"long author", "POST", "/api/books", `{"title":"Book","author":"` + strings.Repeat("a", 121) + `","year":2024}`, 422, "validation_failed"},
		{"high year", "POST", "/api/books", `{"title":"Book","author":"Author","year":2101}`, 422, "validation_failed"},
		{"high price", "POST", "/api/books", `{"title":"Book","author":"Author","year":2024,"price_cents":10000001}`, 422, "validation_failed"},
		{"high stock", "POST", "/api/books", `{"title":"Book","author":"Author","year":2024,"stock":1000001}`, 422, "validation_failed"},
		{"multiple values", "POST", "/api/books", `{} {}`, 400, "invalid_json"},
		{"large body", "POST", "/api/books", `{"title":"` + strings.Repeat("x", 65536) + `"}`, 413, "body_too_large"},
		{"bad id", "GET", "/api/books/zero", "", 400, "invalid_id"},
		{"zero id", "GET", "/api/books/0", "", 400, "invalid_id"},
		{"missing get", "GET", "/api/books/999", "", 404, "book_not_found"},
		{"missing update", "PUT", "/api/books/999", `{"title":"Book","author":"Author","year":2024}`, 404, "book_not_found"},
		{"missing delete", "DELETE", "/api/books/999", "", 404, "book_not_found"},
		{"bad limit", "GET", "/api/books?limit=abc", "", 422, "validation_failed"},
		{"empty limit", "GET", "/api/books?limit=", "", 422, "validation_failed"},
		{"duplicate limit", "GET", "/api/books?limit=1&limit=2", "", 422, "validation_failed"},
		{"large limit", "GET", "/api/books?limit=101", "", 422, "validation_failed"},
		{"zero limit", "GET", "/api/books?limit=0", "", 422, "validation_failed"},
		{"negative offset", "GET", "/api/books?offset=-1", "", 422, "validation_failed"},
		{"bad stock filter", "GET", "/api/books?in_stock=1", "", 422, "validation_failed"},
		{"empty stock filter", "GET", "/api/books?in_stock=", "", 422, "validation_failed"},
		{"unknown route", "GET", "/unknown", "", 404, "route_not_found"},
		{"wrong method", "PATCH", "/api/books/1", `{}`, 405, "method_not_allowed"},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			first := request(app, tc.method, tc.path, tc.body)
			expectError(t, first, tc.status, tc.code)
			second := request(app, tc.method, tc.path, tc.body)
			if first.Body.String() != second.Body.String() {
				t.Fatalf("error changed: first=%s second=%s", first.Body, second.Body)
			}
		})
	}
	wrongType := httptest.NewRequest(http.MethodPost, "/api/books", strings.NewReader(`{}`))
	wrongType.Header.Set("Content-Type", "text/plain")
	recorder := httptest.NewRecorder()
	app.ServeHTTP(recorder, wrongType)
	expectError(t, recorder, 415, "unsupported_media_type")
	empty := httptest.NewRequest(http.MethodPost, "/api/books", nil)
	empty.Header.Set("Content-Type", "application/json")
	recorder = httptest.NewRecorder()
	app.ServeHTTP(recorder, empty)
	expectError(t, recorder, http.StatusBadRequest, "invalid_json")
	if page := readPage(t, request(app, "GET", "/api/books", "")); page.Total != 0 {
		t.Fatalf("failed requests changed state: %+v", page)
	}
}

func TestInstanceIsolationAndMiddleware(t *testing.T) {
	first, second := New(), New()
	created := request(first, "POST", "/api/books", `{"title":"Only first","author":"Author","year":2024}`)
	if created.Code != http.StatusCreated {
		t.Fatalf("create: %d %s", created.Code, created.Body)
	}
	page := readPage(t, request(second, "GET", "/api/books", ""))
	if page.Total != 0 || page.Data == nil {
		t.Fatalf("second instance contains data: %+v", page)
	}
	expectError(t, request(second, "GET", "/api/books/1", ""), 404, "book_not_found")
	created = request(second, "POST", "/api/books", `{"title":"Only second","author":"Author","year":2024}`)
	if created.Code != http.StatusCreated || readBook(t, created).ID != 1 {
		t.Fatalf("second instance id: %d %s", created.Code, created.Body)
	}
	if readBook(t, request(first, "GET", "/api/books/1", "")).Title != "Only first" {
		t.Fatal("second instance changed the first instance")
	}
	health := request(first, "GET", "/health", "")
	if health.Code != 200 || health.Header().Get("X-App-Name") != "echo-bookstore" || strings.TrimSpace(health.Body.String()) != `{"status":"ok"}` {
		t.Fatalf("health: %d %v %s", health.Code, health.Header(), health.Body)
	}
	first.GET("/test-panic", func(c echo.Context) error { panic("test panic") })
	problem := expectError(t, request(first, "GET", "/test-panic", ""), 500, "internal_error")
	if problem.Message != "internal server error" {
		t.Fatalf("panic response: %+v", problem)
	}
}

func request(app http.Handler, method, path, body string) *httptest.ResponseRecorder {
	req := httptest.NewRequest(method, path, strings.NewReader(body))
	if body != "" {
		req.Header.Set("Content-Type", "application/json")
	}
	recorder := httptest.NewRecorder()
	app.ServeHTTP(recorder, req)
	return recorder
}

func readBook(t *testing.T, recorder *httptest.ResponseRecorder) Book {
	t.Helper()
	var response bookResponse
	if err := json.Unmarshal(recorder.Body.Bytes(), &response); err != nil {
		t.Fatalf("book response: %v: %s", err, recorder.Body)
	}
	return response.Data
}

func readPage(t *testing.T, recorder *httptest.ResponseRecorder) bookPage {
	t.Helper()
	if recorder.Code != http.StatusOK {
		t.Fatalf("list status=%d body=%s", recorder.Code, recorder.Body)
	}
	var response bookPage
	if err := json.Unmarshal(recorder.Body.Bytes(), &response); err != nil {
		t.Fatalf("page response: %v: %s", err, recorder.Body)
	}
	return response
}

func expectError(t *testing.T, recorder *httptest.ResponseRecorder, status int, code string) *appError {
	t.Helper()
	if recorder.Code != status || !strings.HasPrefix(recorder.Header().Get("Content-Type"), "application/json") {
		t.Fatalf("error status=%d type=%s body=%s", recorder.Code, recorder.Header().Get("Content-Type"), recorder.Body)
	}
	var response errorResponse
	if err := json.Unmarshal(recorder.Body.Bytes(), &response); err != nil || response.Error == nil {
		t.Fatalf("error response: %v: %s", err, recorder.Body)
	}
	if response.Error.Code != code || response.Error.Message == "" {
		t.Fatalf("error code: got=%+v want=%s", response.Error, code)
	}
	return response.Error
}
