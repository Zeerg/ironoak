package bookstore

import (
	"net/http"

	"github.com/labstack/echo/v4"
)

func registerRoutes(app *echo.Echo, h *handlers) {
	app.GET("/health", func(c echo.Context) error {
		return c.JSON(http.StatusOK, map[string]string{"status": "ok"})
	})
	books := app.Group("/api/books")
	books.GET("", h.list)
	books.POST("", h.create)
	books.GET("/:id", h.get)
	books.PUT("/:id", h.replace)
	books.DELETE("/:id", h.delete)
}
