package bookstore

import (
	"encoding/json"
	"errors"
	"io"
	"mime"
	"net/http"
	"strconv"

	"github.com/labstack/echo/v4"
)

type handlers struct {
	service *service
}

func (h *handlers) create(c echo.Context) error {
	input, err := decodeInput(c)
	if err != nil {
		return err
	}
	book, err := h.service.create(input)
	if err != nil {
		return err
	}
	c.Response().Header().Set("Location", "/api/books/"+strconv.FormatInt(book.ID, 10))
	return c.JSON(http.StatusCreated, bookResponse{Data: book})
}

func (h *handlers) get(c echo.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	book, err := h.service.get(id)
	if err != nil {
		return err
	}
	return c.JSON(http.StatusOK, bookResponse{Data: book})
}

func (h *handlers) replace(c echo.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	input, err := decodeInput(c)
	if err != nil {
		return err
	}
	book, err := h.service.replace(id, input)
	if err != nil {
		return err
	}
	return c.JSON(http.StatusOK, bookResponse{Data: book})
}

func (h *handlers) delete(c echo.Context) error {
	id, err := parseID(c.Param("id"))
	if err != nil {
		return err
	}
	if err := h.service.delete(id); err != nil {
		return err
	}
	return c.NoContent(http.StatusNoContent)
}

func (h *handlers) list(c echo.Context) error {
	limit, err := queryNumber(c, "limit", 20)
	if err != nil {
		return err
	}
	offset, err := queryNumber(c, "offset", 0)
	if err != nil {
		return err
	}
	var inStock *bool
	if values, present := c.QueryParams()["in_stock"]; present {
		if len(values) != 1 || (values[0] != "true" && values[0] != "false") {
			return validationError([]fieldError{{"in_stock", "must be true or false"}})
		}
		value := values[0] == "true"
		inStock = &value
	}
	page, err := h.service.list(listQuery{
		Author: c.QueryParam("author"), Search: c.QueryParam("q"),
		InStock: inStock, Limit: limit, Offset: offset,
	})
	if err != nil {
		return err
	}
	return c.JSON(http.StatusOK, page)
}

func decodeInput(c echo.Context) (BookInput, error) {
	mediaType, _, err := mime.ParseMediaType(c.Request().Header.Get("Content-Type"))
	if err != nil || mediaType != "application/json" {
		return BookInput{}, &appError{status: http.StatusUnsupportedMediaType, Code: "unsupported_media_type", Message: "Content-Type must be application/json"}
	}
	c.Request().Body = http.MaxBytesReader(c.Response().Writer, c.Request().Body, 64*1024)
	decoder := json.NewDecoder(c.Request().Body)
	decoder.DisallowUnknownFields()
	var input *BookInput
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
		return BookInput{}, &appError{status: http.StatusRequestEntityTooLarge, Code: "body_too_large", Message: "body must not exceed 65536 bytes"}
	}
	return BookInput{}, &appError{status: http.StatusBadRequest, Code: "invalid_json", Message: "body must contain one JSON object with known fields"}
}

func parseID(raw string) (int64, error) {
	id, err := strconv.ParseInt(raw, 10, 64)
	if err != nil || id < 1 {
		return 0, &appError{status: http.StatusBadRequest, Code: "invalid_id", Message: "id must be a positive integer"}
	}
	return id, nil
}

func queryNumber(c echo.Context, field string, fallback int) (int, error) {
	values, present := c.QueryParams()[field]
	if !present {
		return fallback, nil
	}
	if len(values) != 1 {
		return 0, validationError([]fieldError{{field, "must be one integer"}})
	}
	value, err := strconv.Atoi(values[0])
	if err != nil {
		return 0, validationError([]fieldError{{field, "must be an integer"}})
	}
	return value, nil
}

func errorHandler(err error, c echo.Context) {
	if c.Response().Committed {
		return
	}
	var problem *appError
	if !errors.As(err, &problem) {
		problem = &appError{status: http.StatusInternalServerError, Code: "internal_error", Message: "internal server error"}
		var frameworkError *echo.HTTPError
		if errors.As(err, &frameworkError) {
			switch frameworkError.Code {
			case http.StatusNotFound:
				problem = &appError{status: http.StatusNotFound, Code: "route_not_found", Message: "route not found"}
			case http.StatusMethodNotAllowed:
				problem = &appError{status: http.StatusMethodNotAllowed, Code: "method_not_allowed", Message: "method not allowed"}
			}
		}
	}
	if writeErr := c.JSON(problem.status, errorResponse{Error: problem}); writeErr != nil {
		c.Logger().Error(writeErr)
	}
}
