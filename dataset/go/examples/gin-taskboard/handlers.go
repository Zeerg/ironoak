package taskboard

import (
	"encoding/json"
	"errors"
	"io"
	"mime"
	"net/http"
	"strconv"

	"github.com/gin-gonic/gin"
)

type handlers struct {
	service *service
}

func handle(endpoint func(*gin.Context) error) gin.HandlerFunc {
	return func(c *gin.Context) {
		if err := endpoint(c); err != nil {
			writeError(c, err)
		}
	}
}

func (h *handlers) create(c *gin.Context) error {
	input, err := decodeInput(c)
	if err != nil {
		return err
	}
	task, err := h.service.create(input)
	if err != nil {
		return err
	}
	c.Header("Location", "/api/tasks/"+strconv.FormatInt(task.ID, 10))
	c.JSON(http.StatusCreated, taskResponse{Data: task})
	return nil
}

func (h *handlers) get(c *gin.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	task, err := h.service.get(id)
	if err != nil {
		return err
	}
	c.JSON(http.StatusOK, taskResponse{Data: task})
	return nil
}

func (h *handlers) replace(c *gin.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	input, err := decodeInput(c)
	if err != nil {
		return err
	}
	task, err := h.service.replace(id, input)
	if err != nil {
		return err
	}
	c.JSON(http.StatusOK, taskResponse{Data: task})
	return nil
}

func (h *handlers) delete(c *gin.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	if err := h.service.delete(id); err != nil {
		return err
	}
	c.Status(http.StatusNoContent)
	return nil
}

func (h *handlers) list(c *gin.Context) error {
	limit, err := parseNumber(c.DefaultQuery("limit", "20"), "limit")
	if err != nil {
		return err
	}
	offset, err := parseNumber(c.DefaultQuery("offset", "0"), "offset")
	if err != nil {
		return err
	}
	page, err := h.service.list(listQuery{Status: c.Query("status"), Search: c.Query("q"), Limit: limit, Offset: offset})
	if err != nil {
		return err
	}
	c.JSON(http.StatusOK, page)
	return nil
}

func decodeInput(c *gin.Context) (TaskInput, error) {
	mediaType, _, err := mime.ParseMediaType(c.GetHeader("Content-Type"))
	if err != nil || mediaType != "application/json" {
		return TaskInput{}, &appError{status: http.StatusUnsupportedMediaType, Code: "unsupported_media_type", Message: "Content-Type must be application/json"}
	}
	c.Request.Body = http.MaxBytesReader(c.Writer, c.Request.Body, 64*1024)
	decoder := json.NewDecoder(c.Request.Body)
	decoder.DisallowUnknownFields()
	var input *TaskInput
	err = decoder.Decode(&input)
	if err == nil && input != nil {
		var extra any
		err = decoder.Decode(&extra)
		if errors.Is(err, io.EOF) {
			return *input, nil
		}
	}
	var tooLarge *http.MaxBytesError
	if errors.As(err, &tooLarge) {
		return TaskInput{}, &appError{status: http.StatusRequestEntityTooLarge, Code: "body_too_large", Message: "body must not exceed 65536 bytes"}
	}
	return TaskInput{}, &appError{status: http.StatusBadRequest, Code: "invalid_json", Message: "body must contain one JSON object with known fields"}
}

func parseID(raw string) (int64, error) {
	id, err := strconv.ParseInt(raw, 10, 64)
	if err != nil || id < 1 {
		return 0, &appError{status: http.StatusBadRequest, Code: "invalid_id", Message: "id must be a positive integer"}
	}
	return id, nil
}

func parseNumber(raw, field string) (int, error) {
	value, err := strconv.Atoi(raw)
	if err != nil {
		return 0, validationError([]fieldError{{field, "must be an integer"}})
	}
	return value, nil
}

func writeError(c *gin.Context, err error) {
	var problem *appError
	if !errors.As(err, &problem) {
		problem = &appError{status: http.StatusInternalServerError, Code: "internal_error", Message: "internal server error"}
	}
	c.AbortWithStatusJSON(problem.status, errorResponse{Error: problem})
}
