package bookstore

import (
	"net/http"

	"github.com/labstack/echo/v4"
)

func responseHeaders(next echo.HandlerFunc) echo.HandlerFunc {
	return func(c echo.Context) error {
		c.Response().Header().Set("X-App-Name", "echo-bookstore")
		return next(c)
	}
}

func recoverPanics(next echo.HandlerFunc) echo.HandlerFunc {
	return func(c echo.Context) (err error) {
		defer func() {
			if recovered := recover(); recovered != nil {
				err = &appError{status: http.StatusInternalServerError, Code: "internal_error", Message: "internal server error"}
			}
		}()
		return next(c)
	}
}
