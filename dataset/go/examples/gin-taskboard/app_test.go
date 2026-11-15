package taskboard

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"strings"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestTaskLifecycle(t *testing.T) {
	app := New()
	created := request(app, http.MethodPost, "/api/tasks", `{"title":"  Write tests  ","description":"cover handlers","priority":2}`)
	if created.Code != http.StatusCreated || created.Header().Get("Location") != "/api/tasks/1" {
		t.Fatalf("create: status=%d headers=%v body=%s", created.Code, created.Header(), created.Body)
	}
	task := readTask(t, created)
	if task.ID != 1 || task.Title != "Write tests" || task.Status != "todo" || task.Priority != 2 {
		t.Fatalf("unexpected created task: %+v", task)
	}
	got := request(app, http.MethodGet, "/api/tasks/1", "")
	if got.Code != http.StatusOK || readTask(t, got) != task {
		t.Fatalf("get: status=%d body=%s", got.Code, got.Body)
	}
	expectError(t, request(app, http.MethodPut, "/api/tasks/1", `{"title":"Invalid replacement","priority":0}`), 422, "validation_failed")
	if readTask(t, request(app, http.MethodGet, "/api/tasks/1", "")) != task {
		t.Fatal("invalid update changed the stored task")
	}
	second := request(app, http.MethodPost, "/api/tasks", `{"title":"Review docs","status":"doing","priority":1}`)
	if second.Code != http.StatusCreated {
		t.Fatalf("second create: %d %s", second.Code, second.Body)
	}
	updated := request(app, http.MethodPut, "/api/tasks/1", `{"title":"Write tests","description":"done","status":"done","priority":3}`)
	if updated.Code != http.StatusOK || readTask(t, updated).Status != "done" {
		t.Fatalf("update: status=%d body=%s", updated.Code, updated.Body)
	}
	page := readPage(t, request(app, http.MethodGet, "/api/tasks?status=done&q=WRITE&limit=1", ""))
	if page.Total != 1 || page.Limit != 1 || page.Offset != 0 || len(page.Data) != 1 || page.Data[0].ID != 1 {
		t.Fatalf("filtered page: %+v", page)
	}
	page = readPage(t, request(app, http.MethodGet, "/api/tasks?limit=1&offset=1", ""))
	if page.Total != 2 || len(page.Data) != 1 || page.Data[0].ID != 2 {
		t.Fatalf("second page: %+v", page)
	}
	deleted := request(app, http.MethodDelete, "/api/tasks/1", "")
	if deleted.Code != http.StatusNoContent || deleted.Body.Len() != 0 {
		t.Fatalf("delete: status=%d body=%s", deleted.Code, deleted.Body)
	}
	expectError(t, request(app, http.MethodGet, "/api/tasks/1", ""), http.StatusNotFound, "task_not_found")
	expectError(t, request(app, http.MethodDelete, "/api/tasks/1", ""), http.StatusNotFound, "task_not_found")
	page = readPage(t, request(app, http.MethodGet, "/api/tasks?offset=100", ""))
	if page.Total != 1 || len(page.Data) != 0 || page.Data == nil {
		t.Fatalf("empty page must use an array: %+v", page)
	}
}

func TestValidationAndStableErrors(t *testing.T) {
	app := New()
	problem := expectError(t, request(app, http.MethodPost, "/api/tasks", `{"title":" ","status":"blocked","priority":0}`), http.StatusUnprocessableEntity, "validation_failed")
	wantFields := []fieldError{
		{"title", "must contain between 1 and 120 characters"},
		{"status", "must be todo, doing, or done"},
		{"priority", "must be between 1 and 3"},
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
		{"malformed", "POST", "/api/tasks", `{"title":`, 400, "invalid_json"},
		{"unknown field", "POST", "/api/tasks", `{"title":"Task","priority":1,"extra":true}`, 400, "invalid_json"},
		{"null", "POST", "/api/tasks", `null`, 400, "invalid_json"},
		{"empty object", "POST", "/api/tasks", `{}`, 422, "validation_failed"},
		{"array", "POST", "/api/tasks", `[]`, 400, "invalid_json"},
		{"wrong field type", "POST", "/api/tasks", `{"title":42,"priority":1}`, 400, "invalid_json"},
		{"long title", "POST", "/api/tasks", `{"title":"` + strings.Repeat("a", 121) + `","priority":1}`, 422, "validation_failed"},
		{"long description", "POST", "/api/tasks", `{"title":"Task","description":"` + strings.Repeat("a", 1001) + `","priority":1}`, 422, "validation_failed"},
		{"multiple values", "POST", "/api/tasks", `{"title":"Task","priority":1} {}`, 400, "invalid_json"},
		{"large body", "POST", "/api/tasks", `{"title":"` + strings.Repeat("x", 65536) + `","priority":1}`, 413, "body_too_large"},
		{"bad id", "GET", "/api/tasks/zero", "", 400, "invalid_id"},
		{"zero id", "GET", "/api/tasks/0", "", 400, "invalid_id"},
		{"missing get", "GET", "/api/tasks/999", "", 404, "task_not_found"},
		{"missing update", "PUT", "/api/tasks/999", `{"title":"Task","priority":1}`, 404, "task_not_found"},
		{"missing delete", "DELETE", "/api/tasks/999", "", 404, "task_not_found"},
		{"bad limit", "GET", "/api/tasks?limit=abc", "", 422, "validation_failed"},
		{"large limit", "GET", "/api/tasks?limit=101", "", 422, "validation_failed"},
		{"zero limit", "GET", "/api/tasks?limit=0", "", 422, "validation_failed"},
		{"negative offset", "GET", "/api/tasks?offset=-1", "", 422, "validation_failed"},
		{"bad status", "GET", "/api/tasks?status=blocked", "", 422, "validation_failed"},
		{"unknown route", "GET", "/unknown", "", 404, "route_not_found"},
		{"wrong method", "PATCH", "/api/tasks/1", `{}`, 405, "method_not_allowed"},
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
	wrongType := httptest.NewRequest(http.MethodPost, "/api/tasks", strings.NewReader(`{}`))
	wrongType.Header.Set("Content-Type", "text/plain")
	recorder := httptest.NewRecorder()
	app.ServeHTTP(recorder, wrongType)
	expectError(t, recorder, http.StatusUnsupportedMediaType, "unsupported_media_type")
	empty := httptest.NewRequest(http.MethodPost, "/api/tasks", nil)
	empty.Header.Set("Content-Type", "application/json")
	recorder = httptest.NewRecorder()
	app.ServeHTTP(recorder, empty)
	expectError(t, recorder, http.StatusBadRequest, "invalid_json")
	if page := readPage(t, request(app, "GET", "/api/tasks", "")); page.Total != 0 {
		t.Fatalf("failed requests changed state: %+v", page)
	}
}

func TestInstanceIsolationAndMiddleware(t *testing.T) {
	first, second := New(), New()
	created := request(first, "POST", "/api/tasks", `{"title":"Only first","priority":1}`)
	if created.Code != http.StatusCreated {
		t.Fatalf("create: %d %s", created.Code, created.Body)
	}
	page := readPage(t, request(second, "GET", "/api/tasks", ""))
	if page.Total != 0 || page.Data == nil {
		t.Fatalf("second instance contains data: %+v", page)
	}
	expectError(t, request(second, "GET", "/api/tasks/1", ""), 404, "task_not_found")
	created = request(second, "POST", "/api/tasks", `{"title":"Only second","priority":1}`)
	if created.Code != http.StatusCreated || readTask(t, created).ID != 1 {
		t.Fatalf("second instance id: %d %s", created.Code, created.Body)
	}
	if readTask(t, request(first, "GET", "/api/tasks/1", "")).Title != "Only first" {
		t.Fatal("second instance changed the first instance")
	}
	health := request(first, "GET", "/health", "")
	if health.Code != 200 || health.Header().Get("X-App-Name") != "gin-taskboard" || health.Body.String() != `{"status":"ok"}` {
		t.Fatalf("health: %d %v %s", health.Code, health.Header(), health.Body)
	}
	first.GET("/test-panic", func(c *gin.Context) { panic("test panic") })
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

func readTask(t *testing.T, recorder *httptest.ResponseRecorder) Task {
	t.Helper()
	var response taskResponse
	if err := json.Unmarshal(recorder.Body.Bytes(), &response); err != nil {
		t.Fatalf("task response: %v: %s", err, recorder.Body)
	}
	return response.Data
}

func readPage(t *testing.T, recorder *httptest.ResponseRecorder) taskPage {
	t.Helper()
	if recorder.Code != http.StatusOK {
		t.Fatalf("list status=%d body=%s", recorder.Code, recorder.Body)
	}
	var response taskPage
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
